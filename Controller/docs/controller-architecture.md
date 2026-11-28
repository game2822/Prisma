# Prisma Controller Architecture

## Overview

The **Prisma Controller** is the separate desktop application operated from the
control room. It discovers, pairs with, and drives Prisma Nodes over the local
theatre network.

It is intentionally a **separate project** from the Prisma Node:

- Node project: `/home/game28/Projects/Perso/Dev/Theatre/Prisma/Node/`
- Controller project: `/home/game28/Projects/Perso/Dev/Theatre/Prisma/Controller/`

The two projects never import one another. They communicate exclusively through
the versioned Prisma protocol.

## Responsibility split

### Prisma Node (`.../Prisma/Node/`)

- Onboarding, identity, network configuration.
- Projector output and (future) video playback engine.
- Hardware monitoring.
- Node communication service (future backend).
- Executing authenticated commands.

### Prisma Controller (`.../Prisma/Controller/`)

- Automatic node discovery.
- Node registry.
- Pairing.
- Authentication.
- Trusted device management.
- Connections.
- Heartbeats.
- Sending commands.
- Receiving telemetry.
- Control room UI.
- Future media management / playback orchestration / sync.

## Protocol

Both projects maintain compatible, versioned protocol implementations
(`prisma-protocol` crate inside each workspace for now; to be extracted into a
standalone shared crate when useful).

- Message envelope: protocol version, message ID, message type, timestamp, payload.
- Categories: connection, telemetry, command.
- Commands: identify, rename, ping, play, stop, pause, seek, set output,
  restart playback, update software, reboot, shutdown.
- Command responses: command ID, acknowledgement, success/failure, structured
  error, execution status; retries reuse command IDs to avoid double execution.
- Errors: typed error codes with structured payloads.
- Capabilities: exchanged during connection setup.

Compatibility helper: `prisma_protocol::is_compatible(peer_version, min, max)`.

## Transport and security

- Transport: WebSocket for persistent communication; mDNS/DNS-SD for discovery.
- Authentication: token-based, trusted controller registry; node ID is not a secret.
- Pairing: request/approval/rejection lifecycle with expiry and revocation.
- Logging: structured logs; secrets must never be logged.

## Current implementation status

This project currently contains the foundation only:

- Workspace and shared protocol crate.
- Controller backend foundations (runtime, registry, trusted node records,
  heartbeat state machine, config persistence).
- Initial GPUI application shell (header, status pill, nodes/settings navigation).

The networking stack, pairing flow, and live discovery are intentionally not
implemented yet; the backend abstractions are in place to be wired to real
services without UI changes later.

## Build and run

```bash
cd /home/game28/Projects/Perso/Dev/Theatre/Prisma/Controller
cargo check --workspace
cargo test --workspace
cargo run -p prisma-controller
```
