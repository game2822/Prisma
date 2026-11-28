# Prisma Node architecture

## Process boundaries

The presentation layer is not the source of truth. The node runtime owns state and exposes it to the UI.

### Planned components

- `node-core`: lifecycle state machine, node identity, configuration.
- `controller-link`: discovery, authenticated transport, heartbeat, reconnect.
- `media-engine`: GStreamer pipeline and playback lifecycle.
- `display-manager`: output discovery, resolution and display selection.
- `diagnostics`: structured logs, health and support bundle.
- `node-ui`: GPUI screens for boot, discovery, pairing, ready and diagnostics.

## Lifecycle

`Booting -> NetworkUnavailable | DiscoveringController -> WaitingForController -> Pairing -> Linked`

A linked node should transition to `Reconnecting` if the controller disappears, then recover automatically.

## Reliability rules

- UI failure must not terminate the node runtime.
- Controller loss must not crash media services.
- Node identity must survive reboots.
- Pairing must be authenticated; discovery alone never authorizes a controller.
- Never assume the controller and node share a fixed IP address.
