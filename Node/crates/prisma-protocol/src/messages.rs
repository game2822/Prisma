//! Typed wire messages for the Prisma protocol.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::capabilities::Capabilities;
use crate::commands::CommandRequest;
use crate::errors::ErrorPayload;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    Hello,
    Welcome,
    Authentication,
    AuthenticationResult,
    PairingRequest,
    PairingApproval,
    PairingRejection,
    Disconnect,
    Error,
    Heartbeat,
    NodeStatus,
    NetworkStatus,
    HardwareInfo,
    DisplayInfo,
    PlaybackStatus,
    Health,
    Command,
}

impl MessageType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hello => "hello",
            Self::Welcome => "welcome",
            Self::Authentication => "authentication",
            Self::AuthenticationResult => "authentication_result",
            Self::PairingRequest => "pairing_request",
            Self::PairingApproval => "pairing_approval",
            Self::PairingRejection => "pairing_rejection",
            Self::Disconnect => "disconnect",
            Self::Error => "error",
            Self::Heartbeat => "heartbeat",
            Self::NodeStatus => "node_status",
            Self::NetworkStatus => "network_status",
            Self::HardwareInfo => "hardware_info",
            Self::DisplayInfo => "display_info",
            Self::PlaybackStatus => "playback_status",
            Self::Health => "health",
            Self::Command => "command",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::Hello
            | Self::Welcome
            | Self::Authentication
            | Self::AuthenticationResult
            | Self::PairingRequest
            | Self::PairingApproval
            | Self::PairingRejection
            | Self::Disconnect
            | Self::Error => "connection",
            Self::Heartbeat
            | Self::NodeStatus
            | Self::NetworkStatus
            | Self::HardwareInfo
            | Self::DisplayInfo
            | Self::PlaybackStatus
            | Self::Health => "telemetry",
            Self::Command => "command",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelloPayload {
    pub node_id: Uuid,
    pub display_name: Option<String>,
    pub protocol_version: u32,
    pub capabilities: Capabilities,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WelcomePayload {
    pub controller_id: Uuid,
    pub pairing_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthenticationPayload {
    pub token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthenticationResultPayload {
    pub success: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorPayload>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingRequestPayload {
    pub pairing_id: Uuid,
    pub node_id: Uuid,
    pub controller_id: Uuid,
    pub nonce: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingApprovalPayload {
    pub pairing_id: Uuid,
    pub approved: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingRejectionPayload {
    pub pairing_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisconnectPayload {
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatPayload {
    pub node_id: Uuid,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeStatusPayload {
    pub node_id: Uuid,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkStatusPayload {
    pub node_id: Uuid,
    pub interface: String,
    pub connected: bool,
    pub ip_address: Option<String>,
    pub ssid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareInfoPayload {
    pub node_id: Uuid,
    pub cpu: Option<String>,
    pub memory_mb: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayInfoPayload {
    pub node_id: Uuid,
    pub output: Option<String>,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackStatusPayload {
    pub node_id: Uuid,
    pub state: String,
    pub title: Option<String>,
    pub position_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthPayload {
    pub node_id: Uuid,
    pub healthy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Payload {
    Hello {
        hello: HelloPayload,
    },
    Welcome {
        welcome: WelcomePayload,
    },
    Authentication {
        authentication: AuthenticationPayload,
    },
    AuthenticationResult {
        result: AuthenticationResultPayload,
    },
    PairingRequest {
        pairing_request: PairingRequestPayload,
    },
    PairingApproval {
        pairing_approval: PairingApprovalPayload,
    },
    PairingRejection {
        pairing_rejection: PairingRejectionPayload,
    },
    Disconnect {
        disconnect: DisconnectPayload,
    },
    Error {
        error: ErrorPayload,
    },
    Heartbeat {
        heartbeat: HeartbeatPayload,
    },
    NodeStatus {
        node_status: NodeStatusPayload,
    },
    NetworkStatus {
        network_status: NetworkStatusPayload,
    },
    HardwareInfo {
        hardware_info: HardwareInfoPayload,
    },
    DisplayInfo {
        display_info: DisplayInfoPayload,
    },
    PlaybackStatus {
        playback_status: PlaybackStatusPayload,
    },
    Health {
        health: HealthPayload,
    },
    Command {
        command: CommandRequest,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope<P> {
    pub protocol_version: u32,
    pub message_id: Uuid,
    pub message_type: MessageType,
    pub timestamp_ms: u64,
    pub payload: P,
}

impl<P> Envelope<P> {
    pub fn new(message_type: MessageType, payload: P) -> Self {
        Self {
            protocol_version: crate::PROTOCOL_VERSION,
            message_id: Uuid::new_v4(),
            message_type,
            timestamp_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_millis() as u64)
                .unwrap_or(0),
            payload,
        }
    }
}

impl<P> Envelope<P> {
    pub fn protocol_version(&self) -> u32 {
        self.protocol_version
    }

    pub fn timestamp(&self) -> u64 {
        self.timestamp_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_round_trips_through_json() {
        let envelope = Envelope::new(
            MessageType::Heartbeat,
            HeartbeatPayload {
                node_id: Uuid::new_v4(),
                timestamp_ms: 1_700_000_000_000,
            },
        );

        let json = serde_json::to_string(&envelope).expect("envelope should serialize");
        let parsed: Envelope<HeartbeatPayload> =
            serde_json::from_str(&json).expect("envelope should parse");

        assert_eq!(parsed.message_type, MessageType::Heartbeat);
        assert_eq!(parsed.protocol_version(), crate::PROTOCOL_VERSION);
        assert_eq!(parsed.timestamp(), envelope.timestamp_ms);
    }
}
