//! Client-side room networking for piggy.
//!
//! This crate is transport- and clock-agnostic: the UI drives [`RoomClient::poll`],
//! tests inject a fake transport and fake clock, and the real runtime uses
//! [`TcpTransport`] + [`SystemClock`]. The wire protocol lives in
//! `piggy_room::protocol` and is reused, not copied.

pub mod client;
pub mod clock;
pub mod discovery;
pub mod error;
pub mod event;
pub mod model;
pub mod transport;

pub use client::{ClientConfig, ConnectionState, RoomClient};
pub use clock::{Clock, SystemClock};
pub use error::{ClientError, ClientErrorCode};
pub use event::ClientEvent;
pub use model::{
    Gesture, InteractionKind, PlayerSnapshot, RoomChatEvent, RoomGameSnapshot, RoomInteractEvent,
    RoomInvite, RoomSnapshot, RoundState, SessionInfo,
};
pub use transport::{Connection, RecvOutcome, TcpTransport, TlsOptions, TlsTransport, Transport};

/// Version reported in the hello frame.
pub const CLIENT_VERSION: &str = env!("CARGO_PKG_VERSION");
