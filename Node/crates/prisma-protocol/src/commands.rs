//! Command definitions exchanged between Controllers and Nodes.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::ErrorPayload;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    Identify,
    Rename { node_name: String },
    Ping,
    Play { request_id: String },
    Stop,
    Pause,
    Seek { position_ms: u64 },
    SetOutput { output: String },
    RestartPlayback,
    UpdateSoftware,
    Reboot,
    Shutdown,
}

impl Command {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Identify => "identify",
            Self::Rename { .. } => "rename",
            Self::Ping => "ping",
            Self::Play { .. } => "play",
            Self::Stop => "stop",
            Self::Pause => "pause",
            Self::Seek { .. } => "seek",
            Self::SetOutput { .. } => "set_output",
            Self::RestartPlayback => "restart_playback",
            Self::UpdateSoftware => "update_software",
            Self::Reboot => "reboot",
            Self::Shutdown => "shutdown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandRequest {
    pub command_id: Uuid,
    pub command: Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandResponse {
    pub command_id: Uuid,
    pub acknowledged: bool,
    pub status: CommandStatus,
    pub success: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorPayload>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandStatus {
    Accepted,
    Executed,
    Failed,
}
