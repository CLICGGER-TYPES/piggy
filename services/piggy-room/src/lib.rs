//! Self-hosted room service core: protocol v1, in-memory room table, limits.
//!
//! M3.1 deliberately uses a thread per connection and one room-table mutex. The
//! target is 1v1/LAN scale; `RoomHub` is transport-free so a later switch to an
//! async runtime does not change the state machine.

pub mod audit;
pub mod discovery;
pub mod hub;
pub mod limiter;
pub mod policy;
pub mod protocol;
pub mod room_code;
pub mod server;
pub mod store;
pub mod token;

/// Stable service name used in logs and the `welcome` frame.
pub const SERVICE_NAME: &str = "piggy-room";

/// Crate version, wired from Cargo.
pub const SERVICE_VERSION: &str = env!("CARGO_PKG_VERSION");
