//! Transport abstraction plus real TCP and TLS implementations.
//!
//! The client only needs line send/receive and a close; tests implement these
//! traits with scripted frames. Real connections use a short read timeout so
//! [`crate::RoomClient::poll`] never blocks for long.

use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use piggy_room::protocol::MAX_FRAME_BYTES;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use rustls_pki_types::ServerName;

pub(crate) const TLS_PREFIX: &str = "tls://";

/// Result of one non-blocking-ish receive attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecvOutcome {
    Frame(Vec<u8>),
    /// No complete frame right now; the connection is still usable.
    WouldBlock,
    /// Peer closed or the socket errored.
    Closed,
}

pub trait Connection: Send {
    fn send_line(&mut self, line: &[u8]) -> io::Result<()>;
    fn recv_line(&mut self) -> io::Result<RecvOutcome>;
    fn close(&mut self);

    /// Whether this connection uses TLS.
    fn is_tls(&self) -> bool {
        false
    }
}

pub trait Transport: Send {
    fn connect(&mut self, addr: &str, timeout: Duration) -> io::Result<Box<dyn Connection>>;
}

/// Real TCP transport with newline framing.
#[derive(Debug, Clone)]
pub struct TcpTransport {
    /// Read timeout used to poll instead of blocking forever.
    pub read_poll_timeout: Duration,
}

impl Default for TcpTransport {
    fn default() -> Self {
        Self {
            read_poll_timeout: Duration::from_millis(50),
        }
    }
}

impl TcpTransport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_read_poll_timeout(timeout: Duration) -> Self {
        Self {
            read_poll_timeout: timeout,
        }
    }
}

impl Transport for TcpTransport {
    fn connect(&mut self, addr: &str, timeout: Duration) -> io::Result<Box<dyn Connection>> {
        let stream = match addr.strip_prefix(TLS_PREFIX) {
            Some(addr) => connect_tls(addr, timeout, &TlsOptions::default())?,
            None => RoomStream::Tcp(connect_tcp(addr, || Ok(timeout))?),
        };
        framed_connection(stream, self.read_poll_timeout, timeout)
    }
}

#[derive(Debug, Clone, Default)]
pub struct TlsOptions {
    /// Use TLS even when the address has no `tls://` prefix.
    pub enabled: bool,
    /// PEM roots for this connection. By default, use the Web PKI roots.
    pub ca_cert_path: Option<PathBuf>,
    /// Override the certificate name and, for a DNS name, the SNI.
    pub server_name: Option<String>,
}

/// TCP transport that accepts custom TLS trust roots and a server name override.
#[derive(Debug, Clone)]
pub struct TlsTransport {
    options: TlsOptions,
    pub read_poll_timeout: Duration,
}

impl TlsTransport {
    pub fn new(options: TlsOptions) -> Self {
        Self {
            options,
            read_poll_timeout: TcpTransport::default().read_poll_timeout,
        }
    }
}

impl Transport for TlsTransport {
    fn connect(&mut self, addr: &str, timeout: Duration) -> io::Result<Box<dyn Connection>> {
        let stream = match addr.strip_prefix(TLS_PREFIX) {
            Some(addr) => connect_tls(addr, timeout, &self.options)?,
            None if self.options.enabled => connect_tls(addr, timeout, &self.options)?,
            None => RoomStream::Tcp(connect_tcp(addr, || Ok(timeout))?),
        };
        framed_connection(stream, self.read_poll_timeout, timeout)
    }
}

fn connect_tcp(addr: &str, remaining: impl Fn() -> io::Result<Duration>) -> io::Result<TcpStream> {
    let mut last_error = io::Error::new(
        io::ErrorKind::AddrNotAvailable,
        format!("no address for {addr}"),
    );
    for target in addr.to_socket_addrs()? {
        match TcpStream::connect_timeout(&target, remaining()?) {
            Ok(stream) => {
                stream.set_nodelay(true)?;
                return Ok(stream);
            }
            Err(err) => last_error = err,
        }
    }
    Err(last_error)
}

fn connect_tls(addr: &str, timeout: Duration, options: &TlsOptions) -> io::Result<RoomStream> {
    let started = Instant::now();
    let remaining = || {
        timeout
            .checked_sub(started.elapsed())
            .filter(|time| !time.is_zero())
            .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "TLS connect timed out"))
    };
    let mut conn = tls_client(addr, options)
        .map_err(|err| io::Error::new(err.kind(), format!("TLS configuration: {err}")))?;
    let mut socket = connect_tcp(addr, remaining)?;
    // complete_io may perform several reads and writes. Reapply the remaining
    // budget per operation so partial TLS records cannot extend the deadline.
    conn.complete_io(&mut HandshakeIo {
        socket: &mut socket,
        remaining,
    })
    .and_then(|_| remaining())
    .map_err(|err| io::Error::new(err.kind(), format!("TLS handshake failed: {err}")))?;
    Ok(RoomStream::Tls(Box::new(StreamOwned::new(conn, socket))))
}

fn tls_client(addr: &str, options: &TlsOptions) -> io::Result<ClientConnection> {
    let host = options
        .server_name
        .as_deref()
        .or_else(|| addr.rsplit_once(':').map(|(host, _)| host))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected host:port"))?;
    let host = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    let server_name = ServerName::try_from(host.to_owned()).map_err(io::Error::other)?;
    let mut roots = RootCertStore::empty();
    if let Some(path) = &options.ca_cert_path {
        let mut pem = BufReader::new(File::open(path)?);
        for cert in rustls_pemfile::certs(&mut pem) {
            roots.add(cert?).map_err(io::Error::other)?;
        }
        if roots.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "CA PEM contains no certificates",
            ));
        }
    } else {
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    }

    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    ClientConnection::new(Arc::new(config), server_name).map_err(io::Error::other)
}

struct HandshakeIo<'a, F> {
    socket: &'a mut TcpStream,
    remaining: F,
}

impl<F: Fn() -> io::Result<Duration>> Read for HandshakeIo<'_, F> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.socket.set_read_timeout(Some((self.remaining)()?))?;
        self.socket.read(buf)
    }
}

impl<F: Fn() -> io::Result<Duration>> Write for HandshakeIo<'_, F> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.socket.set_write_timeout(Some((self.remaining)()?))?;
        self.socket.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.socket.flush()
    }
}

type TlsConnection = StreamOwned<ClientConnection, TcpStream>;

enum RoomStream {
    Tcp(TcpStream),
    Tls(Box<TlsConnection>),
}

impl RoomStream {
    fn socket(&self) -> &TcpStream {
        match self {
            Self::Tcp(stream) => stream,
            Self::Tls(stream) => &stream.sock,
        }
    }
}

fn framed_connection(
    stream: RoomStream,
    read_poll_timeout: Duration,
    write_timeout: Duration,
) -> io::Result<Box<dyn Connection>> {
    stream.socket().set_read_timeout(Some(read_poll_timeout))?;
    stream.socket().set_write_timeout(Some(write_timeout))?;
    Ok(Box::new(LineConnection {
        stream,
        buffer: Vec::new(),
    }))
}

struct LineConnection {
    stream: RoomStream,
    buffer: Vec<u8>,
}

impl Connection for LineConnection {
    fn send_line(&mut self, line: &[u8]) -> io::Result<()> {
        let writer: &mut dyn Write = match &mut self.stream {
            RoomStream::Tcp(stream) => stream,
            RoomStream::Tls(stream) => stream.as_mut(),
        };
        writer.write_all(line)?;
        writer.flush()
    }

    fn recv_line(&mut self) -> io::Result<RecvOutcome> {
        let reader: &mut dyn Read = match &mut self.stream {
            RoomStream::Tcp(stream) => stream,
            RoomStream::Tls(stream) => stream.as_mut(),
        };
        loop {
            if let Some(pos) = self.buffer.iter().position(|byte| *byte == b'\n') {
                let mut line: Vec<u8> = self.buffer.drain(..=pos).collect();
                line.pop();
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                return Ok(RecvOutcome::Frame(line));
            }
            if self.buffer.len() > MAX_FRAME_BYTES {
                return Ok(RecvOutcome::Closed);
            }
            let mut chunk = [0u8; 4096];
            match reader.read(&mut chunk) {
                Ok(0) => return Ok(RecvOutcome::Closed),
                Ok(n) => self.buffer.extend_from_slice(&chunk[..n]),
                Err(err)
                    if err.kind() == io::ErrorKind::WouldBlock
                        || err.kind() == io::ErrorKind::TimedOut =>
                {
                    return Ok(RecvOutcome::WouldBlock);
                }
                Err(err) => return Err(err),
            }
        }
    }

    fn close(&mut self) {
        let _ = self.stream.socket().shutdown(Shutdown::Both);
    }

    fn is_tls(&self) -> bool {
        matches!(self.stream, RoomStream::Tls(_))
    }
}
