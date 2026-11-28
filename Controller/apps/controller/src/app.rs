use gpui::{Context, Div, FocusHandle, MouseButton, Render, Window, div, prelude::*, px, rgb};

use prisma_controller_core::{ControllerRuntime, RegisteredNode};

const BACKGROUND: u32 = 0x100910;
const PANEL: u32 = 0x211821;
const MINT: u32 = 0x42D7B2;
const WHITE: u32 = 0xF7F3F6;
const MUTED: u32 = 0xB8AEB8;
const BORDER: u32 = 0x3D303E;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControllerRoute {
    Nodes,
    Settings,
}

pub struct ControllerAppRoot {
    runtime: ControllerRuntime,
    focus_handle: FocusHandle,
    route: ControllerRoute,
}

impl ControllerAppRoot {
    pub fn new(focus_handle: FocusHandle) -> Self {
        Self {
            runtime: ControllerRuntime::new(),
            focus_handle,
            route: ControllerRoute::Nodes,
        }
    }

    pub fn open_route(&mut self, route: ControllerRoute, cx: &mut Context<Self>) {
        if self.route == route {
            return;
        }
        self.route = route;
        cx.notify();
    }

    fn render_header(&self) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .border_1()
            .border_color(rgb(0x493B49).opacity(0.86))
            .px(px(40.))
            .py(px(22.))
            .child(self.render_brand())
            .child(self.render_status_pill())
    }

    fn render_brand(&self) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(
                div()
                    .size(px(44.))
                    .rounded(px(14.))
                    .bg(rgb(MINT).opacity(0.13))
                    .child(div().size(px(18.)).rounded(px(6.)).bg(rgb(MINT))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .text_size(px(26.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(WHITE))
                            .child("Prisma Controller"),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(MUTED))
                            .child("Control room console"),
                    ),
            )
    }

    fn render_status_pill(&self) -> impl IntoElement {
        let discovered = self.runtime.registry.len();
        let paired = self
            .runtime
            .registry
            .nodes
            .values()
            .filter(|node| node.paired)
            .count();

        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(16.))
            .py(px(10.))
            .rounded_full()
            .border_1()
            .border_color(rgb(0x3D303E))
            .bg(rgb(PANEL).opacity(0.82))
            .child(div().size(px(8.)).rounded_full().bg(rgb(MINT)))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(MUTED))
                    .child(format!("NODES · {discovered} · {paired} PAIRED")),
            )
    }

    fn render_content(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("controller-content")
            .relative()
            .flex_1()
            .flex()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w(px(1120.))
                    .child(self.render_nav(cx))
                    .child(self.render_route_body(cx)),
            )
    }

    fn render_nav(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap(px(8.))
            .child(self.render_nav_button(
                cx,
                "Nodes",
                ControllerRoute::Nodes,
                self.route == ControllerRoute::Nodes,
            ))
            .child(self.render_nav_button(
                cx,
                "Settings",
                ControllerRoute::Settings,
                self.route == ControllerRoute::Settings,
            ))
    }

    fn render_nav_button(
        &self,
        cx: &mut Context<Self>,
        label: &'static str,
        route: ControllerRoute,
        selected: bool,
    ) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(180.))
            .h(px(42.))
            .rounded(px(12.))
            .border_1()
            .border_color(if selected {
                rgb(MINT).opacity(0.7)
            } else {
                rgb(BORDER)
            })
            .bg(if selected {
                rgb(MINT).opacity(0.16)
            } else {
                rgb(PANEL).opacity(0.6)
            })
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this: &mut ControllerAppRoot, _, _, cx| {
                    this.open_route(route, cx);
                }),
            )
            .child(label)
    }

    fn render_route_body(&self, cx: &mut Context<Self>) -> Div {
        let mut content = div().flex().flex_col().w(px(1120.));
        content = content.child(self.render_nav(cx));
        let body = if self.route == ControllerRoute::Nodes {
            self.render_nodes()
        } else {
            self.render_settings()
        };
        content = content.child(body);
        content
    }

    fn render_nodes(&self) -> Div {
        let nodes: Vec<RegisteredNode> = self.runtime.registry.nodes.values().cloned().collect();

        let mut content = div().flex().flex_col().w(px(1120.));
        content = content.child(
            div()
                .text_size(px(13.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(MUTED))
                .child("DISCOVERED NODES"),
        );

        let mut list = div().flex().flex_col().gap(px(12.));
        if !nodes.is_empty() {
            for node in &nodes {
                list = list.child(self.render_node_row(node));
            }
        }
        if nodes.is_empty() {
            content = content.child(self.render_empty_state());
        } else {
            content = content.child(list);
        }

        content
    }

    fn render_empty_state(&self) -> Div {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .w(px(1120.))
            .py(px(90.))
            .child(
                div()
                    .text_size(px(30.))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(WHITE))
                    .child("No nodes discovered yet"),
            )
            .child(
                div()
                    .max_w(px(560.))
                    .text_size(px(16.))
                    .text_color(rgb(MUTED))
                    .child("Start the Prisma Node service on the theatre network. Discovered nodes will appear here."),
            )
    }

    fn render_node_row(&self, node: &RegisteredNode) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(18.))
            .px(px(24.))
            .py(px(18.))
            .rounded(px(18.))
            .border_1()
            .border_color(rgb(BORDER))
            .bg(rgb(PANEL).opacity(0.6))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .child(self.render_node_dot())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(rgb(WHITE))
                                    .child(
                                        node.name
                                            .clone()
                                            .unwrap_or_else(|| format!("Node {}", node.node_id)),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(rgb(MUTED))
                                    .child(format!("NODE ID · {}", node.node_id)),
                            ),
                    ),
            )
            .child(self.render_node_status(node))
    }

    fn render_node_dot(&self) -> impl IntoElement {
        div().size(px(10.)).rounded_full().bg(rgb(MINT))
    }

    fn render_node_status(&self, node: &RegisteredNode) -> impl IntoElement {
        let label = if node.connected {
            "CONNECTED"
        } else if node.paired {
            "PAIRED"
        } else {
            "DISCOVERED"
        };

        div()
            .px(px(13.))
            .py(px(7.))
            .rounded_full()
            .bg(rgb(MINT).opacity(0.13))
            .text_size(px(12.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(rgb(MINT))
            .child(label)
    }

    fn render_settings(&self) -> Div {
        div()
            .flex()
            .flex_col()
            .w(px(720.))
            .gap(px(14.))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(MUTED))
                    .child("CONNECTION DEFAULTS"),
            )
            .child(self.settings_row(
                "Protocol version".to_string(),
                self.runtime.config.protocol_version.to_string(),
            ))
            .child(self.settings_row(
                "Heartbeat interval".to_string(),
                self.runtime.config.heartbeat_interval_ms.to_string(),
            ))
            .child(self.settings_row(
                "Heartbeat missed threshold".to_string(),
                self.runtime.config.heartbeat_missed_threshold.to_string(),
            ))
    }

    fn settings_row(&self, label: String, value: String) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .w(px(680.))
            .px(px(24.))
            .py(px(18.))
            .rounded(px(18.))
            .border_1()
            .border_color(rgb(BORDER))
            .bg(rgb(PANEL).opacity(0.6))
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(MUTED))
                    .child(label),
            )
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(WHITE))
                    .child(value),
            )
    }
}

impl Render for ControllerAppRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("prisma-controller")
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(WHITE))
            .track_focus(&self.focus_handle)
            .child(self.render_header())
            .child(self.render_content(cx))
    }
}
