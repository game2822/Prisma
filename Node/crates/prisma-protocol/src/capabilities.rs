//! Capability declarations exchanged during connection setup.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Capabilities {
    pub protocol_version: u32,
    pub supports_heartbeat: bool,
    pub supports_playback: bool,
    pub supports_output_switching: bool,
    pub supports_software_update: bool,
    pub supports_reboot: bool,
    pub supports_shutdown: bool,
}

impl Capabilities {
    /// Node capabilities for a given protocol version.
    pub fn node(protocol_version: u32) -> Self {
        Self {
            protocol_version,
            supports_heartbeat: true,
            supports_playback: true,
            supports_output_switching: true,
            supports_software_update: false,
            supports_reboot: true,
            supports_shutdown: true,
        }
    }
}
