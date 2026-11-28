//! Domain events exchanged between backend services and interested clients.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairingState {
    Requested,
    PendingApproval,
    Approved,
    Rejected,
    Expired,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeInfo {
    pub node_id: Uuid,
    pub name: Option<String>,
    pub address: Option<String>,
    pub port: u16,
    pub protocol_version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeStateChangedEvent {
    pub node_id: Uuid,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingStateChangedEvent {
    pub node_id: Uuid,
    pub pairing_state: PairingState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackStateChangedEvent {
    pub node_id: Uuid,
    pub state: String,
    pub position_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthUpdateEvent {
    pub node_id: Uuid,
    pub healthy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AppEvent {
    NodeDiscovered { node: NodeInfo },
    NodeStateChanged { event: NodeStateChangedEvent },
    PairingStateChanged { event: PairingStateChangedEvent },
    PlaybackStateChanged { event: PlaybackStateChangedEvent },
    HealthUpdate { event: HealthUpdateEvent },
}
