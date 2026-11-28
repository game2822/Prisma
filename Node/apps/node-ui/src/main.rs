mod app;
mod keyboard;
mod localization;
mod network;
mod onboarding;
mod screen;

use app::AppRoot;
use gpui::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use prisma_node_core::{NodeIdentity, NodeState, SetupConfiguration};
use tracing_subscriber::EnvFilter;

fn identity_path() -> std::path::PathBuf {
    if let Some(path) = std::env::var_os("PRISMA_NODE_IDENTITY_PATH") {
        return path.into();
    }

    if let Some(path) = std::env::var_os("XDG_STATE_HOME") {
        return std::path::PathBuf::from(path)
            .join("prisma-node")
            .join("identity.json");
    }

    if let Some(home) = std::env::var_os("HOME") {
        return std::path::PathBuf::from(home)
            .join(".local")
            .join("state")
            .join("prisma-node")
            .join("identity.json");
    }

    std::env::temp_dir()
        .join("prisma-node")
        .join("identity.json")
}

fn setup_path() -> std::path::PathBuf {
    if let Some(path) = std::env::var_os("PRISMA_NODE_SETUP_PATH") {
        return path.into();
    }
    if let Some(path) = std::env::var_os("XDG_CONFIG_HOME") {
        return std::path::PathBuf::from(path)
            .join("prisma-node")
            .join("setup.json");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return std::path::PathBuf::from(home)
            .join(".config")
            .join("prisma-node")
            .join("setup.json");
    }
    std::env::temp_dir().join("prisma-node").join("setup.json")
}

fn initial_state(demo_mode: bool) -> NodeState {
    if !demo_mode {
        return NodeState::WaitingForController;
    }

    match std::env::var("PRISMA_UI_DEMO_STATE")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "initializing" => NodeState::Booting,
        "network-unavailable" => NodeState::NetworkUnavailable,
        "discovering" => NodeState::DiscoveringController,
        "discovered" => NodeState::ControllerDiscovered,
        "pairing" => NodeState::Pairing,
        "connected" => NodeState::Linked,
        "disconnected" => NodeState::Reconnecting,
        "pairing-failed" => NodeState::Error,
        _ => NodeState::WaitingForController,
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let identity_path = identity_path();
    let identity = NodeIdentity::load_or_create(&identity_path).unwrap_or_else(|error| {
        tracing::warn!(%error, "Could not load persistent node identity; using a temporary ID");
        NodeIdentity::new()
    });
    let setup_path = setup_path();
    let setup = SetupConfiguration::load_or_default(&setup_path).unwrap_or_else(|error| {
        tracing::warn!(%error, "Could not load setup configuration; starting onboarding");
        SetupConfiguration::default()
    });
    let demo_mode = std::env::var("PRISMA_UI_DEMO").is_ok_and(|value| value == "1");
    let state = initial_state(demo_mode);

    tracing::info!(
        state = ?state,
        node_id = %identity.id,
        setup_completed = setup.setup_completed,
        demo_mode,
        "Starting Prisma Projector Node UI"
    );

    gpui_platform::application().run(move |cx: &mut App| {
        let window_size = size(px(1600.), px(900.));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Fullscreen(Bounds::centered(
                None,
                window_size,
                cx,
            ))),
            ..Default::default()
        };

        cx.open_window(options, |_, cx| {
            cx.new(|cx| {
                AppRoot::new(
                    identity,
                    setup,
                    setup_path,
                    identity_path,
                    state,
                    demo_mode,
                    cx.focus_handle(),
                )
            })
        })
        .expect("failed to open Prisma Node UI window");
    });
}
