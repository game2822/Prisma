//! Runtime primitives shared by the Prisma Projector Node UI and services.

use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeState {
    Booting,
    NetworkUnavailable,
    DiscoveringController,
    WaitingForController,
    ControllerDiscovered,
    Pairing,
    Linked,
    Reconnecting,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeIdentity {
    pub id: Uuid,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControllerInfo {
    pub name: String,
    pub address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum PlaybackStatus {
    Unknown,
    Idle,
    Playing { title: Option<String> },
    OutputUnavailable { message: String },
}

impl Default for PlaybackStatus {
    fn default() -> Self {
        Self::Unknown
    }
}

/// A UI-safe snapshot of the node runtime. The runtime can replace this snapshot
/// whenever lifecycle, controller, or output state changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeSnapshot {
    pub state: NodeState,
    pub controller: Option<ControllerInfo>,
    pub playback: PlaybackStatus,
}

/// Persisted first-boot settings. Network credentials are owned by NetworkManager
/// and are deliberately not stored in Prisma configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetupConfiguration {
    pub setup_completed: bool,
    pub language: String,
    pub node_name: Option<String>,
    pub network_name: Option<String>,
    pub network_kind: Option<String>,
}

impl Default for SetupConfiguration {
    fn default() -> Self {
        Self {
            setup_completed: false,
            language: "en".to_string(),
            node_name: None,
            network_name: None,
            network_kind: None,
        }
    }
}

impl SetupConfiguration {
    pub fn load_or_default(path: impl AsRef<Path>) -> std::io::Result<Self> {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(std::io::Error::other),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    /// Write settings through a sibling temporary file so an interrupted write
    /// cannot leave a partially serialized setup record.
    pub fn save(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(&temporary, bytes)?;
        std::fs::rename(temporary, path)
    }
}

impl NodeSnapshot {
    pub fn new(state: NodeState) -> Self {
        Self {
            state,
            controller: None,
            playback: PlaybackStatus::Unknown,
        }
    }
}

impl Default for NodeSnapshot {
    fn default() -> Self {
        Self::new(NodeState::Booting)
    }
}

impl NodeIdentity {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            display_name: None,
        }
    }

    /// Load the identity stored at `path`, creating it on first launch.
    pub fn load_or_create(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let path = path.as_ref();

        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(std::io::Error::other),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let identity = Self::new();
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let bytes = serde_json::to_vec_pretty(&identity).map_err(std::io::Error::other)?;
                std::fs::write(path, bytes)?;
                Ok(identity)
            }
            Err(error) => Err(error),
        }
    }

    pub fn save(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(&temporary, bytes)?;
        std::fs::rename(temporary, path)
    }
}

impl Default for NodeIdentity {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_state_serializes_predictably() {
        let encoded = serde_json::to_string(&NodeState::WaitingForController).unwrap();
        assert_eq!(encoded, r#""waiting_for_controller""#);
    }

    #[test]
    fn identity_gets_a_unique_id() {
        let first = NodeIdentity::new();
        let second = NodeIdentity::new();
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn identity_load_or_create_persists_the_id() {
        let directory = std::env::temp_dir().join(format!("prisma-node-test-{}", Uuid::new_v4()));
        let path = directory.join("identity.json");

        let first = NodeIdentity::load_or_create(&path).unwrap();
        let second = NodeIdentity::load_or_create(&path).unwrap();

        assert_eq!(first.id, second.id);
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn setup_configuration_defaults_to_first_boot() {
        let directory = std::env::temp_dir().join(format!("prisma-setup-test-{}", Uuid::new_v4()));
        let path = directory.join("setup.json");
        let first = SetupConfiguration::load_or_default(&path).unwrap();
        assert!(!first.setup_completed);
        assert_eq!(first.language, "en");

        let mut configured = first;
        configured.setup_completed = true;
        configured.node_name = Some("Stage Left".to_string());
        configured.save(&path).unwrap();
        assert_eq!(
            SetupConfiguration::load_or_default(&path).unwrap(),
            configured
        );
        std::fs::remove_dir_all(directory).unwrap();
    }
}
