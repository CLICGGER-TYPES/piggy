//! Self-hosted room service core: protocol v1, in-memory room table, limits.
//!
//! Each connection owns its I/O. The transport-free hub serializes room state
//! and produces views and events for the game and administration listeners.

pub mod audit;
mod connection_io;
pub mod discovery;
pub mod hub;
pub mod limiter;
pub mod policy;
pub mod protocol;
pub mod room_code;
pub mod room_game;
pub mod server;
pub mod store;
pub mod token;
mod web_admin;

/// Stable service name used in logs and the `welcome` frame.
pub const SERVICE_NAME: &str = "piggy-room";

/// Crate version, wired from Cargo.
pub const SERVICE_VERSION: &str = env!("CARGO_PKG_VERSION");
