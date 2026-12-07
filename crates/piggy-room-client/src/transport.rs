//! Transport abstraction plus the real TCP implementation.
//!
//! The client only needs line send/receive and a close; tests implement these
//! traits with scripted frames. Real connections use a short read timeout so
//! [`crate::RoomClient::poll`] never blocks for long.

use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use piggy_room::protocol::MAX_FRAME_BYTES;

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
        let addrs: Vec<_> = addr.to_socket_addrs()?.collect();
        if addrs.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::AddrNotAvailable,
                format!("no address for {addr}"),
            ));
        }
        let mut last_error = None;
        for target in addrs {
            match TcpStream::connect_timeout(&target, timeout) {
                Ok(stream) => {
                    stream.set_nodelay(true)?;
                    stream.set_read_timeout(Some(self.read_poll_timeout))?;
                    stream.set_write_timeout(Some(timeout))?;
                    return Ok(Box::new(TcpConnection {
                        stream,
                        buffer: Vec::new(),
                    }));
                }
                Err(err) => last_error = Some(err),
            }
        }
        Err(last_error.unwrap_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, format!("cannot connect to {addr}"))
        }))
    }
}

struct TcpConnection {
    stream: TcpStream,
    buffer: Vec<u8>,
}

impl Connection for TcpConnection {
    fn send_line(&mut self, line: &[u8]) -> io::Result<()> {
        self.stream.write_all(line)?;
        self.stream.flush()
    }

    fn recv_line(&mut self) -> io::Result<RecvOutcome> {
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
            match self.stream.read(&mut chunk) {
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
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
    }
}
