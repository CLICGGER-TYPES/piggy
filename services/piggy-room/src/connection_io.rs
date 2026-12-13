use std::fs::File;
use std::io::{self, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rustls::{ServerConfig, ServerConnection, StreamOwned};
use rustls_pki_types::{CertificateDer, PrivateKeyDer};

pub(crate) const POLL_INTERVAL: Duration = Duration::from_millis(15);

pub(crate) fn tls_config(cert: &Path, key: &Path) -> io::Result<Arc<ServerConfig>> {
    fn load_error(kind: &str, path: &Path, err: impl std::fmt::Display) -> io::Error {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("TLS {kind} {}: {err}", path.display()),
        )
    }

    let load_cert = |err| load_error("certificate", cert, err);
    let mut reader = BufReader::new(File::open(cert).map_err(load_cert)?);
    let certs = rustls_pemfile::certs(&mut reader)
        .collect::<io::Result<Vec<CertificateDer<'static>>>>()
        .map_err(load_cert)?;
    if certs.is_empty() {
        return Err(load_error("certificate", cert, "no certificates found"));
    }
    let load_key = |err| load_error("private key", key, err);
    let mut reader = BufReader::new(File::open(key).map_err(load_key)?);
    let key_der: PrivateKeyDer<'static> = rustls_pemfile::private_key(&mut reader)
        .map_err(load_key)?
        .ok_or_else(|| load_error("private key", key, "no private key found"))?;

    let _ = rustls::crypto::ring::default_provider().install_default();
    let config =
        ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .and_then(|builder| {
                builder
                    .with_no_client_auth()
                    .with_single_cert(certs, key_der)
            })
            .map_err(|err| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("TLS certificate/key: {err}"),
                )
            })?;
    Ok(Arc::new(config))
}

pub(crate) enum ConnectionIo {
    Plain(TcpStream),
    Tls(Box<StreamOwned<ServerConnection, TcpStream>>),
}

pub(crate) fn retry_io(err: &io::Error) -> bool {
    matches!(
        err.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    )
}

fn timed_out() -> io::Error {
    io::Error::from(io::ErrorKind::TimedOut)
}

impl ConnectionIo {
    pub(crate) fn new(stream: TcpStream, tls: Option<&Arc<ServerConfig>>) -> io::Result<Self> {
        // Winsock2 inherits nonblocking mode from the listening socket; restore blocking
        // so read/write timeouts actually sleep instead of spinning at 100% CPU on Windows.
        stream.set_nonblocking(false)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(POLL_INTERVAL))?;
        stream.set_write_timeout(Some(POLL_INTERVAL))?;
        match tls {
            Some(tls) => {
                let conn = ServerConnection::new(Arc::clone(tls)).map_err(io::Error::other)?;
                Ok(Self::Tls(Box::new(StreamOwned::new(conn, stream))))
            }
            None => Ok(Self::Plain(stream)),
        }
    }

    pub(crate) fn handshake(
        &mut self,
        timeout: Duration,
        stopped: impl Fn() -> bool,
    ) -> io::Result<()> {
        let Self::Tls(stream) = self else {
            return Ok(());
        };
        let start = Instant::now();
        while stream.conn.is_handshaking() || stream.conn.wants_write() {
            if start.elapsed() >= timeout || stopped() {
                return Err(timed_out());
            }
            let result = if stream.conn.wants_write() {
                stream.conn.write_tls(&mut stream.sock).map(|_| ())
            } else {
                Self::read_tls(stream).and_then(|n| {
                    if n == 0 {
                        return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
                    }
                    Ok(())
                })
            };
            if let Err(err) = result
                && !retry_io(&err)
            {
                return Err(err);
            }
        }
        Ok(())
    }

    fn read_tls(stream: &mut StreamOwned<ServerConnection, TcpStream>) -> io::Result<usize> {
        let n = stream.conn.read_tls(&mut stream.sock)?;
        stream
            .conn
            .process_new_packets()
            .map_err(io::Error::other)?;
        Ok(n)
    }

    pub(crate) fn write_all(
        &mut self,
        mut bytes: &[u8],
        timeout: Duration,
        stopped: impl Fn() -> bool,
    ) -> io::Result<()> {
        let start = Instant::now();
        let total = bytes.len();
        loop {
            if bytes.is_empty() && !matches!(self, Self::Tls(stream) if stream.conn.wants_write()) {
                return Ok(());
            }
            if stopped() {
                let kind = if bytes.len() == total {
                    io::ErrorKind::Interrupted
                } else {
                    io::ErrorKind::ConnectionAborted
                };
                return Err(io::Error::from(kind));
            }
            if start.elapsed() >= timeout {
                return Err(timed_out());
            }
            let result = match self {
                Self::Tls(stream) if stream.conn.wants_write() => {
                    stream.conn.write_tls(&mut stream.sock).map(|_| None)
                }
                Self::Plain(stream) => stream.write(bytes).map(Some),
                Self::Tls(stream) => stream.conn.writer().write(bytes).map(Some),
            };
            match result {
                Ok(Some(0)) => return Err(io::Error::from(io::ErrorKind::WriteZero)),
                Ok(Some(n)) => bytes = &bytes[n..],
                Ok(None) => {}
                Err(err) if retry_io(&err) => {}
                Err(err) => return Err(err),
            }
        }
    }

    pub(crate) fn close(&mut self) {
        let socket = match self {
            Self::Plain(stream) => stream,
            Self::Tls(stream) => {
                if !stream.conn.is_handshaking() {
                    stream.conn.send_close_notify();
                    let _ = stream.conn.write_tls(&mut stream.sock);
                }
                &mut stream.sock
            }
        };
        let _ = socket.shutdown(Shutdown::Both);
    }
}

impl Read for ConnectionIo {
    /// At most one socket read per call, so the room loop can service queued events.
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Plain(stream) => stream.read(bytes),
            Self::Tls(stream) => {
                if stream.conn.wants_write() {
                    stream.conn.write_tls(&mut stream.sock)?;
                }
                match stream.conn.reader().read(bytes) {
                    Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                        Self::read_tls(stream)?;
                        stream.conn.reader().read(bytes)
                    }
                    result => result,
                }
            }
        }
    }
}
