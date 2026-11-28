//! Error contracts shared by Nodes and Controllers.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidProtocolVersion,
    AuthenticationFailed,
    PairingRejected,
    PairingAlreadyCompleted,
    PairingExpired,
    NodeNotFound,
    Unauthorized,
    InvalidMessage,
    Transport,
    Internal,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidProtocolVersion => "invalid_protocol_version",
            Self::AuthenticationFailed => "authentication_failed",
            Self::PairingRejected => "pairing_rejected",
            Self::PairingAlreadyCompleted => "pairing_already_completed",
            Self::PairingExpired => "pairing_expired",
            Self::NodeNotFound => "node_not_found",
            Self::Unauthorized => "unauthorized",
            Self::InvalidMessage => "invalid_message",
            Self::Transport => "transport",
            Self::Internal => "internal",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorPayload {
    pub code: ErrorCode,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}
