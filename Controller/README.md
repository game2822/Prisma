# Prisma Controller

The Prisma Controller is the separate desktop application operated from the
control room. It is a **separate project** from the Prisma Node and communicates
with Nodes exclusively through the versioned Prisma network protocol.

- Node project: `/home/game28/Projects/Perso/Dev/Theatre/Prisma/Node/`
- Controller project: `/home/game28/Projects/Perso/Dev/Theatre/Prisma/Controller/`

## Current milestone

- Rust workspace established (`apps/controller`, `crates/controller-core`,
  `crates/prisma-protocol`).
- Shared protocol crate with versioned message envelopes, commands, errors,
  capabilities, and events.
- Controller backend foundations: runtime, registry, trusted-node records,
  heartbeat state machine, config persistence.
- Initial GPUI application shell: header, status pill, nodes/settings navigation.

The full networking stack (discovery, pairing, connections, commands) is not
implemented yet; backend foundations are ready to be wired to real services.

## Build

```bash
cd /home/game28/Projects/Perso/Dev/Theatre/Prisma/Controller
cargo check --workspace
cargo test --workspace
cargo run -p prisma-controller
```

## Linux / CachyOS dependencies

The Controller shares the Prisma visual identity with the Node and uses the same
GPUI stack. Install the same system libraries as the Node project, plus:

```bash
sudo pacman -S --needed \
  base-devel cmake pkgconf \
  fontconfig freetype2 \
  wayland libxkbcommon libxkbcommon-x11 \
  libx11 libxcb mesa
```

## Design direction

Dark aubergine and mint visual language, restrained accents, fullscreen-native
GPUI appliance interface. No web views, no desktop shell.
