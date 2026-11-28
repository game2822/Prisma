//! Shared protocol definitions for the Prisma ecosystem.

pub const PROTOCOL_VERSION: u32 = 1;

pub mod capabilities;
pub mod commands;
pub mod errors;
pub mod events;
pub mod messages;

pub use capabilities::Capabilities;
pub use commands::{Command, CommandRequest, CommandResponse};
pub use errors::{ErrorCode, ErrorPayload};
pub use events::{
    AppEvent, HealthUpdateEvent, NodeInfo, NodeStateChangedEvent, PairingState,
    PairingStateChangedEvent, PlaybackStateChangedEvent,
};
pub use messages::{Envelope, MessageType, Payload};

/// Semantic version style compatibility check for protocol negotiations.
pub fn is_compatible(peer_version: u32, min_supported: u32, max_supported: u32) -> bool {
    peer_version >= min_supported && peer_version <= max_supported
}
