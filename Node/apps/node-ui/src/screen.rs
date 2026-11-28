use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, Context, FocusHandle, MouseButton, Render, Transformation,
    Window, div, percentage, prelude::*, px, rgb, svg,
};
use prisma_node_core::{ControllerInfo, NodeIdentity, NodeSnapshot, NodeState, PlaybackStatus};

const BACKGROUND: u32 = 0x100910;
const PANEL: u32 = 0x211821;
const MINT: u32 = 0x42D7B2;
const WHITE: u32 = 0xF7F3F6;
const MUTED: u32 = 0xB8AEB8;
const STATUS_SPINNER: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 42 42">
<circle cx="21" cy="21" r="17" fill="none" stroke="currentColor" stroke-opacity=".22" stroke-width="3"/>
<path d="M21 4a17 17 0 0 1 16 11" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="3"/>
</svg>"#;
const ETHERNET_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
<path d="M8 3v7m8-7v7M7 10h10v4a5 5 0 0 1-10 0v-4Zm5 9v2m-3 0h6" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.7"/>
</svg>"#;
const WIFI_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
<path d="M3 8.5a13.5 13.5 0 0 1 18 0M6.5 12a8.2 8.2 0 0 1 11 0M10 15.5a3 3 0 0 1 4 0" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="1.8"/>
<circle cx="12" cy="19" r="1.2" fill="currentColor"/>
</svg>"#;

pub struct NodeScreen {
    identity: NodeIdentity,
    snapshot: NodeSnapshot,
    network_name: Option<String>,
    network_kind: Option<String>,
    demo_mode: bool,
    focus_handle: FocusHandle,
}

impl NodeScreen {
    pub fn new(
        identity: NodeIdentity,
        state: NodeState,
        network_name: Option<String>,
        network_kind: Option<String>,
        demo_mode: bool,
        focus_handle: FocusHandle,
    ) -> Self {
        let mut snapshot = NodeSnapshot::new(state);
        if demo_mode {
            Self::apply_demo_details(&mut snapshot);
        }

        Self {
            identity,
            snapshot,
            network_name,
            network_kind,
            demo_mode,
            focus_handle,
        }
    }

    pub fn update_snapshot(&mut self, snapshot: NodeSnapshot, cx: &mut Context<Self>) {
        self.snapshot = snapshot;
        cx.notify();
    }

    fn apply_demo_details(snapshot: &mut NodeSnapshot) {
        snapshot.controller = match snapshot.state {
            NodeState::ControllerDiscovered
            | NodeState::Pairing
            | NodeState::Linked
            | NodeState::Reconnecting => Some(ControllerInfo {
                name: "Grand Hall Control".to_string(),
                address: Some("10.0.0.12".to_string()),
            }),
            _ => None,
        };
        snapshot.playback = if snapshot.state == NodeState::Linked {
            PlaybackStatus::Idle
        } else {
            PlaybackStatus::Unknown
        };
    }

    fn change_demo_state(&mut self, key: &str, cx: &mut Context<Self>) {
        if !self.demo_mode {
            return;
        }

        let next = match key {
            "1" => Some(NodeState::Booting),
            "2" => Some(NodeState::WaitingForController),
            "3" => Some(NodeState::ControllerDiscovered),
            "4" => Some(NodeState::Pairing),
            "5" => Some(NodeState::Linked),
            "6" => Some(NodeState::Reconnecting),
            "7" => Some(NodeState::Error),
            "8" => Some(NodeState::NetworkUnavailable),
            _ => None,
        };

        if let Some(next) = next {
            let mut snapshot = self.snapshot.clone();
            snapshot.state = next;
            Self::apply_demo_details(&mut snapshot);
            self.update_snapshot(snapshot, cx);
        }
    }

    fn advance_demo_state(&mut self, cx: &mut Context<Self>) {
        if !self.demo_mode {
            return;
        }

        let next = match self.snapshot.state {
            NodeState::Booting => NodeState::DiscoveringController,
            NodeState::DiscoveringController => NodeState::WaitingForController,
            NodeState::WaitingForController => NodeState::ControllerDiscovered,
            NodeState::ControllerDiscovered => NodeState::Pairing,
            NodeState::Pairing => NodeState::Linked,
            NodeState::Linked => NodeState::Reconnecting,
            NodeState::Reconnecting => NodeState::Error,
            NodeState::Error => NodeState::NetworkUnavailable,
            NodeState::NetworkUnavailable => NodeState::Booting,
        };

        let mut snapshot = self.snapshot.clone();
        snapshot.state = next;
        Self::apply_demo_details(&mut snapshot);
        self.update_snapshot(snapshot, cx);
    }

    fn is_pending(&self) -> bool {
        matches!(
            self.snapshot.state,
            NodeState::Booting
                | NodeState::DiscoveringController
                | NodeState::WaitingForController
                | NodeState::Pairing
                | NodeState::Reconnecting
        )
    }

    fn heading(&self) -> (&'static str, &'static str) {
        match self.snapshot.state {
            NodeState::Booting => ("Preparing Prisma Node", "Just a moment."),
            NodeState::NetworkUnavailable => (
                "Network unavailable",
                "Check the node's network connection to continue.",
            ),
            NodeState::DiscoveringController => ("Finding the", "Prisma Controller…"),
            NodeState::WaitingForController => ("Waiting for the", "Prisma Controller…"),
            NodeState::ControllerDiscovered => {
                ("Controller found.", "Ready to pair this projector node.")
            }
            NodeState::Pairing => ("Pairing with your", "Prisma Controller…"),
            NodeState::Linked => ("Connected to your", "Prisma Controller."),
            NodeState::Reconnecting => {
                ("Connection interrupted.", "Reconnecting to the controller…")
            }
            NodeState::Error => (
                "Pairing couldn't be completed.",
                "The node is ready to try again.",
            ),
        }
    }

    fn description(&self) -> &'static str {
        match self.snapshot.state {
            NodeState::Booting => "Prisma Node is preparing its projector interface.",
            NodeState::NetworkUnavailable => {
                "Connect this node to the theatre network. Prisma will resume automatically."
            }
            NodeState::DiscoveringController => {
                "This projector node is looking for its assigned Prisma Controller."
            }
            NodeState::WaitingForController => {
                "This projector node is ready to be linked with the Prisma Controller."
            }
            NodeState::ControllerDiscovered => {
                "A controller is available on the network. Confirm pairing from the controller."
            }
            NodeState::Pairing => {
                "Approve this node from the Prisma Controller to complete secure pairing."
            }
            NodeState::Linked => "This projector node is linked and ready to receive playback.",
            NodeState::Reconnecting => {
                "Playback status will return when the controller connection is restored."
            }
            NodeState::Error => {
                "No connection was made. Start a new pairing request from the controller."
            }
        }
    }

    fn status_label(&self) -> &'static str {
        match self.snapshot.state {
            NodeState::Booting => "Starting Prisma Node",
            NodeState::NetworkUnavailable => "Waiting for network",
            NodeState::DiscoveringController => "Looking for your controller",
            NodeState::WaitingForController => "Ready for controller discovery",
            NodeState::ControllerDiscovered => "Pairing approval required",
            NodeState::Pairing => "Pairing in progress",
            NodeState::Linked => "Connection healthy",
            NodeState::Reconnecting => "Attempting to reconnect",
            NodeState::Error => "Pairing failed",
        }
    }

    fn controller_details(&self) -> Option<(String, String)> {
        self.snapshot.controller.as_ref().map(|controller| {
            (
                controller.name.clone(),
                controller
                    .address
                    .clone()
                    .unwrap_or_else(|| "Connection details pending".to_string()),
            )
        })
    }

    fn render_header(&self) -> impl IntoElement {
        let network_name = self.network_name.as_deref().unwrap_or("No network");
        let online = !matches!(
            self.snapshot.state,
            NodeState::Booting | NodeState::NetworkUnavailable | NodeState::Reconnecting
        );
        let icon = match self.network_kind.as_deref() {
            Some("ethernet") => svg()
                .size(px(22.))
                .data(ETHERNET_ICON.as_bytes())
                .text_color(rgb(WHITE))
                .into_any_element(),
            Some("wifi") => svg()
                .size(px(22.))
                .data(WIFI_ICON.as_bytes())
                .text_color(rgb(WHITE))
                .into_any_element(),
            _ => node_glyph().into_any_element(),
        };

        div().flex().items_center().justify_end().child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .px(px(24.))
                .py(px(13.))
                .rounded_full()
                .border_1()
                .border_color(rgb(0x3D303E))
                .bg(rgb(PANEL).opacity(0.82))
                .child(icon)
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(rgb(WHITE))
                        .child(network_name.to_string()),
                )
                .child(div().size(px(11.)).rounded_full().bg(if online {
                    rgb(MINT)
                } else {
                    rgb(0xE6A970)
                })),
        )
    }

    fn render_status_indicator(&self) -> impl IntoElement {
        if self.is_pending() {
            svg()
                .size(px(42.))
                .data(STATUS_SPINNER.as_bytes())
                .text_color(rgb(MINT))
                .with_animation(
                    "node-status-spinner",
                    Animation::new(Duration::from_millis(2200)).repeat_synced(),
                    |element, delta| {
                        element.with_transformation(Transformation::rotate(percentage(delta)))
                    },
                )
                .into_any_element()
        } else {
            div()
                .relative()
                .size(px(42.))
                .rounded_full()
                .border_2()
                .border_color(rgb(MINT).opacity(0.24))
                .child(
                    div()
                        .absolute()
                        .top(px(-2.))
                        .left(px(16.))
                        .size(px(8.))
                        .rounded_full()
                        .bg(rgb(MINT)),
                )
                .into_any_element()
        }
    }

    fn render_main(&self) -> impl IntoElement {
        let (line_one, line_two) = self.heading();
        let line_two_color = if matches!(
            self.snapshot.state,
            NodeState::NetworkUnavailable | NodeState::Error
        ) {
            rgb(0xE6A970)
        } else {
            rgb(MINT)
        };

        let mut content = div()
            .relative()
            .flex()
            .flex_col()
            .w(px(920.))
            .gap(px(26.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(0.))
                    .child(
                        div()
                            .text_size(px(68.))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(WHITE))
                            .child(line_one),
                    )
                    .child(
                        div()
                            .text_size(px(68.))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(line_two_color)
                            .child(line_two),
                    ),
            )
            .child(
                div()
                    .w(px(680.))
                    .text_size(px(25.))
                    .line_height(px(34.))
                    .text_color(rgb(MUTED))
                    .child(self.description()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(20.))
                    .w(px(690.))
                    .min_h(px(82.))
                    .px(px(28.))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(0x382B39))
                    .bg(rgb(PANEL).opacity(0.86))
                    .child(self.render_status_indicator())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .text_color(rgb(WHITE))
                                    .child(self.status_label()),
                            )
                            .when_some(self.controller_details(), |this, (name, address)| {
                                this.child(
                                    div()
                                        .text_size(px(14.))
                                        .text_color(rgb(MUTED))
                                        .child(format!("{name}  ·  {address}")),
                                )
                            }),
                    ),
            );

        if self.snapshot.state == NodeState::Linked {
            content = content.child(self.render_playback_status());
        }
        content.with_animation(
            format!("node-state-{:?}", self.snapshot.state),
            Animation::new(Duration::from_millis(420)),
            |element, delta| element.opacity(0.78 + delta * 0.22),
        )
    }

    fn render_playback_status(&self) -> impl IntoElement {
        let label = match &self.snapshot.playback {
            PlaybackStatus::Unknown => "Playback and output status will appear here".to_string(),
            PlaybackStatus::Idle => "Output ready  ·  awaiting playback".to_string(),
            PlaybackStatus::Playing { title: Some(title) } => format!("Playing  ·  {title}"),
            PlaybackStatus::Playing { title: None } => "Playback is active".to_string(),
            PlaybackStatus::OutputUnavailable { message } => {
                format!("Output unavailable  ·  {message}")
            }
        };

        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .ml(px(6.))
            .child(div().h(px(1.)).w(px(36.)).bg(rgb(MINT).opacity(0.55)))
            .child(div().text_size(px(15.)).text_color(rgb(MUTED)).child(label))
    }

    fn render_identity(&self) -> impl IntoElement {
        let name = self
            .identity
            .display_name
            .as_deref()
            .unwrap_or("Projector Node");

        div()
            .flex()
            .flex_col()
            .gap(px(7.))
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(WHITE))
                    .child(name.to_string()),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(MUTED).opacity(0.9))
                    .child(format!("NODE ID  ·  {}", self.identity.id)),
            )
    }

    fn render_footer(&self) -> impl IntoElement {
        let help = match self.snapshot.state {
            NodeState::NetworkUnavailable => {
                "Check that this node is connected to the theatre network."
            }
            NodeState::Error => "Start a new pairing request from the Prisma Controller.",
            NodeState::Reconnecting => {
                "The node will reconnect automatically when the controller returns."
            }
            NodeState::Linked => "This node is ready for scheduled playback.",
            _ => "Make sure the Prisma Controller is on the same network.",
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .border_t_1()
            .border_color(rgb(0x493B49).opacity(0.86))
            .pt(px(28.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(18.))
                    .child(info_glyph())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(rgb(WHITE))
                                    .child("Need help?"),
                            )
                            .child(div().text_size(px(14.)).text_color(rgb(MUTED)).child(help)),
                    ),
            )
            .child(self.render_identity())
    }
}

impl Render for NodeScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("prisma-node-screen")
            .flex()
            .flex_col()
            .size_full()
            .relative()
            .overflow_hidden()
            .rounded_xl()
            .border_1()
            .border_color(rgb(0x382638))
            .bg(rgb(BACKGROUND))
            .text_color(rgb(WHITE))
            .p(px(64.))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                this.change_demo_state(&event.keystroke.key, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    if event.modifiers.alt && event.modifiers.control {
                        this.advance_demo_state(cx);
                    }
                }),
            )
            .child(self.render_header())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .flex()
                    .items_center()
                    .child(self.render_main()),
            )
            .child(self.render_footer())
    }
}

fn node_glyph() -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .size(px(24.))
        .gap(px(2.))
        .child(
            div()
                .w(px(17.))
                .h(px(11.))
                .border_1()
                .border_color(rgb(WHITE)),
        )
        .child(div().w(px(19.)).h(px(1.)).bg(rgb(WHITE)))
        .child(div().w(px(9.)).h(px(2.)).bg(rgb(WHITE)))
}

fn info_glyph() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(42.))
        .rounded_full()
        .border_2()
        .border_color(rgb(WHITE))
        .child(
            div()
                .text_size(px(24.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(WHITE))
                .child("i"),
        )
}
