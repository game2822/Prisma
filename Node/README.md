# Prisma Node

The software runtime for Prisma projector nodes.

## Current milestone

- Rust workspace established.
- `prisma-node-core` contains shared node state and persistent identity primitives.
- `prisma-node-ui` is a native fullscreen GPUI appliance interface with first-boot setup and lifecycle views.
- Controller discovery, pairing, media playback and display management are intentionally not implemented yet.

## Architecture

```text
apps/
  node-ui/       GPUI onboarding and appliance presentation
    localization.rs  English, French, Dutch and German resources
    keyboard.rs      reusable touch keyboard
    network.rs       asynchronous NetworkManager D-Bus integration
    onboarding.rs    first-boot wizard
crates/
  node-core/     Shared state, identity, setup configuration
systemd/         Service units (later)
docs/            Architecture notes
```

The UI must never own critical node functionality. The node core and media pipeline should continue working if the UI exits.

## Build

```bash
cargo check --workspace
cargo test --workspace
cargo run -p prisma-node-ui
```

GPUI is pre-1.0. The first Cargo resolution creates `Cargo.lock`; commit it so every node build uses the same dependency versions.

On first launch, the node opens the onboarding flow. The persistent identity is
created and stored at
`$XDG_STATE_HOME/prisma-node/identity.json`, or
`$HOME/.local/state/prisma-node/identity.json` when `XDG_STATE_HOME` is unset.
Set `PRISMA_NODE_IDENTITY_PATH` to override the location.
Setup preferences are stored at `$XDG_CONFIG_HOME/prisma-node/setup.json`, or
`$HOME/.config/prisma-node/setup.json` by default. Override with
`PRISMA_NODE_SETUP_PATH`. Wi-Fi credentials are managed by NetworkManager and
are not written into Prisma's setup file.

### Onboarding development

Use separate temporary paths to test first boot without touching the node's
normal identity or configuration:

```bash
PRISMA_NODE_SETUP_PATH=/tmp/prisma-setup-test.json \
PRISMA_NODE_IDENTITY_PATH=/tmp/prisma-identity-test.json \
cargo run -p prisma-node-ui
```

Reset onboarding by removing the setup file (the node identity is preserved):

```bash
rm "$HOME/.config/prisma-node/setup.json"
```

Network setup uses the system D-Bus NetworkManager service. Ensure
NetworkManager is installed, running, and allowed to manage the node's
interfaces. Without it, onboarding shows a network error instead of simulating
a connection.

### UI state development

After setup is complete, the normal launch opens in the waiting view without
inventing a controller or claiming that discovery has completed. Discovery,
pairing, and playback services are not connected to the UI yet. To inspect
those lifecycle views, explicitly enable isolated development fixtures:

```bash
PRISMA_UI_DEMO=1 PRISMA_UI_DEMO_STATE=connected cargo run -p prisma-node-ui
```

Supported `PRISMA_UI_DEMO_STATE` values are `initializing`, `waiting`,
`discovered`, `pairing`, `connected`, `disconnected`, `pairing-failed`,
`network-unavailable`, and `discovering`. While demo mode is enabled, press
`1`–`8` to jump between views, or use **Alt+Ctrl+left-click** anywhere in the
window to advance through the lifecycle. The connected controller and output
details are static fixtures and are never used in a normal launch.

## Linux / CachyOS dependencies

Install the build and graphics development packages:

```bash
sudo pacman -S --needed \
  base-devel cmake pkgconf \
  fontconfig freetype2 \
  wayland libxkbcommon libxkbcommon-x11 \
  libx11 libxcb mesa
```

First-boot network setup also requires NetworkManager and a running system D-Bus:

```bash
sudo pacman -S --needed networkmanager dbus
sudo systemctl enable --now NetworkManager
```

Install Rust with rustup if needed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup update stable
```

Then build from this directory:

```bash
cargo check --workspace
```

If GPUI reports a missing system library, install the corresponding CachyOS/Arch development package and retry.

## Design direction

The node's first-run UI follows Prisma's dark aubergine and mint visual language. No desktop wallpaper, fake projector illustration, or desktop shell. The UI is a fullscreen appliance interface.

## Planned milestones

1. First-boot onboarding, persistent settings and NetworkManager setup.
2. mDNS/DNS-SD controller discovery.
3. Authenticated pairing and controller assignment.
4. Heartbeat, reconnect and diagnostics.
5. GStreamer media pipeline and Intel hardware decode.
6. systemd service, watchdog and appliance image.
