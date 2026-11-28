//! Controller backend foundations.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const DEFAULT_PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControllerConfig {
    pub protocol_version: u32,
    pub heartbeat_interval_ms: u64,
    pub heartbeat_missed_threshold: u32,
}

impl Default for ControllerConfig {
    fn default() -> Self {
        Self {
            protocol_version: DEFAULT_PROTOCOL_VERSION,
            heartbeat_interval_ms: 5_000,
            heartbeat_missed_threshold: 3,
        }
    }
}

impl ControllerConfig {
    pub fn load_from(path: &Path) -> Result<Self, std::io::Error> {
        let bytes = std::fs::read(path)?;
        let value: ControllerConfig =
            serde_json::from_slice(&bytes).map_err(std::io::Error::other)?;
        Ok(Self {
            protocol_version: value.protocol_version,
            heartbeat_interval_ms: value.heartbeat_interval_ms,
            heartbeat_missed_threshold: value.heartbeat_missed_threshold,
        })
    }

    pub fn save_to(&self, path: &Path) -> Result<(), std::io::Error> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, bytes)?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustedNode {
    pub node_id: Uuid,
    pub name: Option<String>,
    pub credential: Option<String>,
    pub paired: bool,
    pub paired_at: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredNode {
    pub node_id: Uuid,
    pub name: Option<String>,
    pub address: Option<String>,
    pub port: u16,
    pub protocol_version: u32,
    pub paired: bool,
    pub connected: bool,
    pub last_heartbeat_ms: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ControllerRegistry {
    pub nodes: HashMap<Uuid, RegisteredNode>,
}

impl ControllerRegistry {
    pub fn upsert(&mut self, node: RegisteredNode) {
        self.nodes.insert(node.node_id, node);
    }

    pub fn remove(&mut self, node_id: Uuid) {
        self.nodes.remove(&node_id);
    }

    pub fn get(&self, node_id: Uuid) -> Option<&RegisteredNode> {
        self.nodes.get(&node_id)
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HeartbeatState {
    pub last_heartbeat_ms: Option<u64>,
    pub missed_heartbeats: u32,
}

impl HeartbeatState {
    pub fn record_heartbeat(&mut self, now_ms: u64) {
        self.last_heartbeat_ms = Some(now_ms);
        self.missed_heartbeats = 0;
    }

    pub fn record_missed_heartbeat(&mut self, now_ms: u64) {
        self.last_heartbeat_ms = Some(now_ms);
        self.missed_heartbeats = self.missed_heartbeats.saturating_add(1);
    }

    pub fn missed_heartbeats(&self) -> u32 {
        self.missed_heartbeats
    }

    pub fn is_healthy(&self, missed_threshold: u32) -> bool {
        self.last_heartbeat_ms.is_some() && self.missed_heartbeats < missed_threshold
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControllerRuntime {
    pub config: ControllerConfig,
    pub registry: ControllerRegistry,
}

impl Default for ControllerRuntime {
    fn default() -> Self {
        Self {
            config: ControllerConfig::default(),
            registry: ControllerRegistry::default(),
        }
    }
}

impl ControllerRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn discover(&mut self, node: RegisteredNode) {
        tracing::debug!(node_id = %node.node_id, "controller registered discovered node");
        self.registry.upsert(node);
    }

    pub fn forget(&mut self, node_id: Uuid) {
        tracing::debug!(node_id = %node_id, "controller forgot node");
        self.registry.remove(node_id);
    }
}

pub use prisma_protocol::events::{AppEvent, PairingState};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_config_defaults_to_current_protocol_version() {
        let config = ControllerConfig::default();

        assert_eq!(config.protocol_version, DEFAULT_PROTOCOL_VERSION);
        assert_eq!(config.heartbeat_interval_ms, 5_000);
        assert_eq!(config.heartbeat_missed_threshold, 3);
    }

    #[test]
    fn registry_upserts_and_removes_nodes() {
        let mut registry = ControllerRegistry::default();
        let node = RegisteredNode {
            node_id: Uuid::new_v4(),
            name: Some("Grand Hall".to_string()),
            address: Some("192.168.1.20".to_string()),
            port: 8787,
            protocol_version: 1,
            paired: true,
            connected: true,
            last_heartbeat_ms: Some(1_700_000_000_000),
        };

        registry.upsert(node.clone());
        assert_eq!(registry.len(), 1);
        assert_eq!(
            registry.get(node.node_id).unwrap().name,
            Some("Grand Hall".to_string())
        );

        registry.remove(node.node_id);
        assert!(registry.is_empty());
    }

    #[test]
    fn heartbeat_clears_misses_on_success() {
        let mut state = HeartbeatState::default();

        assert!(!state.is_healthy(3));

        state.record_heartbeat(1_700_000_000_000);
        assert!(state.is_healthy(3));
        assert_eq!(state.missed_heartbeats(), 0);

        state.record_missed_heartbeat(1_700_000_005_000);
        state.record_missed_heartbeat(1_700_000_010_000);
        assert!(state.is_healthy(3));

        state.record_missed_heartbeat(1_700_000_015_000);
        assert!(!state.is_healthy(3));
        assert_eq!(state.missed_heartbeats(), 3);
    }
}
