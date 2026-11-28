//! Shared protocol definitions for the Prisma ecosystem.
//!
//! Prisma messages travel over a local transport (WebSocket today, mDNS/DNS-SD
//! announcements for discovery). The protocol crate owns the wire contracts so
//! the Node service, Controller backend, and both GPUI applications speak the
//! same typed language.

/// Current wire protocol version implemented by this build.
pub const PROTOCOL_VERSION: u32 = 1;

pub mod capabilities;
pub mod commands;
pub mod errors;
pub mod events;
pub mod messages;

pub use capabilities::Capabilities;
pub use commands::{Command, CommandRequest, CommandResponse};
pub use errors::{ErrorCode, ErrorPayload};
pub use events::{AppEvent, PairingState};
pub use messages::{Envelope, MessageType, Payload};

/// Semantic version style compatibility check for protocol negotiations.
///
/// The initial implementation supports exactly one version; future revisions
/// should widen the accepted range rather than replace the envelope format.
pub fn is_compatible(peer_version: u32, min_supported: u32, max_supported: u32) -> bool {
    peer_version >= min_supported && peer_version <= max_supported
}
