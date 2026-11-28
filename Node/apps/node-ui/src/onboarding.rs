use std::{path::PathBuf, time::Duration};

use gpui::{
    Animation, AnimationExt as _, App, Context, FocusHandle, MouseButton, Render, WeakEntity,
    Window, div, prelude::*, px, rgb, svg,
};
use prisma_node_core::{NodeIdentity, SetupConfiguration};

use crate::{
    app::AppRoot,
    keyboard::{self, Key, KeyboardState},
    localization::Locale,
    network::{self, NetworkOverview, WifiNetwork},
};

const BACKGROUND: u32 = 0x100910;
const SURFACE: u32 = 0x281F2A;
const BORDER: u32 = 0x443646;
const MINT: u32 = 0x42D7B2;
const WHITE: u32 = 0xF7F3F6;
const MUTED: u32 = 0xB8AEB8;
const ETHERNET_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
<path d="M8 3v7m8-7v7M7 10h10v4a5 5 0 0 1-10 0v-4Zm5 9v2m-3 0h6" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.7"/>
</svg>"#;
const WIFI_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
<path d="M3 8.5a13.5 13.5 0 0 1 18 0M6.5 12a8.2 8.2 0 0 1 11 0M10 15.5a3 3 0 0 1 4 0" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="1.8"/>
<circle cx="12" cy="19" r="1.2" fill="currentColor"/>
</svg>"#;
const LOCK_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
<rect x="5" y="10" width="14" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.7"/>
<path d="M8 10V7a4 4 0 0 1 8 0v3" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="1.7"/>
</svg>"#;
const OPEN_ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
<circle cx="12" cy="12" r="8" fill="none" stroke="currentColor" stroke-width="1.7"/>
<path d="M12 8v8m-4-4h8" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="1.7"/>
</svg>"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Welcome,
    Language,
    Name,
    Network,
    WifiList,
    WifiConnect,
    Review,
    Complete,
}

impl Step {
    fn transition_rank(self) -> u8 {
        match self {
            Self::Welcome => 0,
            Self::Language => 1,
            Self::Name => 2,
            Self::Network => 3,
            Self::WifiList => 4,
            Self::WifiConnect => 5,
            Self::Review => 6,
            Self::Complete => 7,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TextTarget {
    NodeName,
    Password,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ScanState {
    NotStarted,
    Scanning,
    Results(Vec<WifiNetwork>),
    Empty,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConnectState {
    Idle,
    Connecting,
    Connected,
    Failed(ConnectFailure),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConnectFailure {
    PasswordRejected,
    NetworkUnavailable,
    General,
}

pub struct Onboarding {
    identity: NodeIdentity,
    setup: SetupConfiguration,
    setup_path: PathBuf,
    identity_path: PathBuf,
    parent: WeakEntity<AppRoot>,
    focus_handle: FocusHandle,
    step: Step,
    transition_direction: f32,
    transition_from_progress: usize,
    name: String,
    password: String,
    password_visible: bool,
    keyboard_visible: bool,
    keyboard: KeyboardState,
    text_target: Option<TextTarget>,
    validation_error: bool,
    persistence_error: bool,
    network_overview: Option<NetworkOverview>,
    network_error: bool,
    scanning: ScanState,
    scan_generation: u64,
    selected_wifi: Option<WifiNetwork>,
    connection: ConnectState,
    connection_generation: u64,
    selected_network_name: Option<String>,
    selected_network_kind: Option<String>,
    checking_network: bool,
    review_generation: u64,
    review_error: bool,
}

impl Onboarding {
    pub fn new(
        identity: NodeIdentity,
        setup: SetupConfiguration,
        setup_path: PathBuf,
        identity_path: PathBuf,
        parent: WeakEntity<AppRoot>,
        focus_handle: FocusHandle,
    ) -> Self {
        let name = setup
            .node_name
            .clone()
            .or_else(|| identity.display_name.clone())
            .unwrap_or_default();
        Self {
            identity,
            selected_network_name: setup.network_name.clone(),
            selected_network_kind: setup.network_kind.clone(),
            setup,
            setup_path,
            identity_path,
            parent,
            focus_handle,
            step: Step::Welcome,
            transition_direction: 1.0,
            transition_from_progress: 1,
            name,
            password: String::new(),
            password_visible: false,
            keyboard_visible: false,
            keyboard: KeyboardState::default(),
            text_target: None,
            validation_error: false,
            persistence_error: false,
            network_overview: None,
            network_error: false,
            scanning: ScanState::NotStarted,
            scan_generation: 0,
            selected_wifi: None,
            connection: ConnectState::Idle,
            connection_generation: 0,
            checking_network: false,
            review_generation: 0,
            review_error: false,
        }
    }

    fn locale(&self) -> Locale {
        Locale::from_code(&self.setup.language)
    }

    fn save_setup(&mut self) -> bool {
        match self.setup.save(&self.setup_path) {
            Ok(()) => {
                self.persistence_error = false;
                true
            }
            Err(_) => {
                self.persistence_error = true;
                false
            }
        }
    }

    fn choose_locale(&mut self, locale: Locale, cx: &mut Context<Self>) {
        self.setup.language = locale.code().to_string();
        self.save_setup();
        cx.notify();
    }

    fn go_to(&mut self, step: Step, cx: &mut Context<Self>) {
        self.transition_from_progress = self.step_number();
        self.transition_direction = if step.transition_rank() >= self.step.transition_rank() {
            1.0
        } else {
            -1.0
        };
        if self.step == Step::WifiConnect && step != Step::WifiConnect {
            self.connection_generation = self.connection_generation.wrapping_add(1);
        }
        if self.checking_network && step != Step::Review {
            self.checking_network = false;
            self.review_generation = self.review_generation.wrapping_add(1);
        }
        self.step = step;
        self.validation_error = false;
        self.persistence_error = false;
        self.keyboard_visible = false;
        self.text_target = None;
        cx.notify();
    }

    fn next(&mut self, cx: &mut Context<Self>) {
        match self.step {
            Step::Welcome => self.go_to(Step::Language, cx),
            Step::Language => self.go_to(Step::Name, cx),
            Step::Name => {
                let trimmed = self.name.trim();
                let length = trimmed.chars().count();
                if !(2..=40).contains(&length) || trimmed.chars().any(char::is_control) {
                    self.validation_error = true;
                    cx.notify();
                    return;
                }
                self.name = trimmed.to_string();
                self.identity.display_name = Some(self.name.clone());
                self.setup.node_name = Some(self.name.clone());
                if self.identity.save(&self.identity_path).is_err() || !self.save_setup() {
                    self.persistence_error = true;
                    cx.notify();
                    return;
                }
                self.go_to(Step::Network, cx);
                self.load_network_overview(cx);
            }
            Step::Network => {
                if self.selected_network_kind.as_deref() == Some("ethernet")
                    && self
                        .network_overview
                        .as_ref()
                        .is_some_and(|overview| overview.ethernet_carrier)
                {
                    self.selected_network_name = Some("Ethernet".to_string());
                    self.setup.network_name = self.selected_network_name.clone();
                    self.setup.network_kind = Some("ethernet".to_string());
                    if !self.save_setup() {
                        cx.notify();
                        return;
                    }
                    self.go_to(Step::Review, cx);
                }
            }
            Step::WifiConnect => {
                if self.connection == ConnectState::Connected {
                    self.setup.network_name = self.selected_network_name.clone();
                    self.setup.network_kind = Some("wifi".to_string());
                    if !self.save_setup() {
                        cx.notify();
                        return;
                    }
                    self.go_to(Step::Review, cx);
                }
            }
            Step::Review => self.finish_setup(cx),
            Step::WifiList => {}
            Step::Complete => self.continue_to_node(cx),
        }
    }

    fn back(&mut self, cx: &mut Context<Self>) {
        match self.step {
            Step::Welcome => {}
            Step::Language => self.go_to(Step::Welcome, cx),
            Step::Name => self.go_to(Step::Language, cx),
            Step::Network => self.go_to(Step::Name, cx),
            Step::WifiList => self.go_to(Step::Network, cx),
            Step::WifiConnect => self.go_to(Step::WifiList, cx),
            Step::Review => {
                if self.selected_network_kind.as_deref() == Some("wifi") {
                    self.go_to(Step::WifiList, cx);
                } else {
                    self.go_to(Step::Network, cx);
                }
            }
            Step::Complete => {}
        }
    }

    fn load_network_overview(&mut self, cx: &mut Context<Self>) {
        self.network_error = false;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = network::overview().await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(overview) => {
                        this.network_error = !overview.network_manager_available;
                        this.network_overview = Some(overview);
                    }
                    Err(_) => {
                        this.network_overview = Some(NetworkOverview::default());
                        this.network_error = true;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn open_wifi(&mut self, cx: &mut Context<Self>) {
        self.selected_network_kind = Some("wifi".to_string());
        self.go_to(Step::WifiList, cx);
        self.start_scan(cx);
    }

    fn continue_with_connected_wifi(&mut self, cx: &mut Context<Self>) {
        let Some(ssid) = self
            .network_overview
            .as_ref()
            .and_then(|overview| overview.connected_ssid.clone())
        else {
            return;
        };
        self.selected_network_kind = Some("wifi".to_string());
        self.selected_network_name = Some(ssid.clone());
        self.setup.network_kind = Some("wifi".to_string());
        self.setup.network_name = Some(ssid);
        if !self.save_setup() {
            cx.notify();
            return;
        }
        self.go_to(Step::Review, cx);
    }

    fn start_scan(&mut self, cx: &mut Context<Self>) {
        self.scan_generation += 1;
        let generation = self.scan_generation;
        self.scanning = ScanState::Scanning;
        cx.notify();

        cx.spawn(async move |this, cx| {
            if network::request_wifi_scan().await.is_err() {
                let _ = this.update(cx, |this, cx| {
                    if this.scan_generation == generation {
                        this.scanning = ScanState::Failed;
                        cx.notify();
                    }
                });
                return;
            }

            cx.background_executor()
                .timer(Duration::from_millis(1800))
                .await;
            let result = network::wifi_networks().await;
            let _ = this.update(cx, |this, cx| {
                if this.scan_generation != generation {
                    return;
                }
                this.scanning = match result {
                    Ok(networks) if networks.is_empty() => ScanState::Empty,
                    Ok(networks) => ScanState::Results(networks),
                    Err(_) => ScanState::Failed,
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn select_wifi(&mut self, network: WifiNetwork, cx: &mut Context<Self>) {
        self.connection_generation = self.connection_generation.wrapping_add(1);
        let same_network = self
            .selected_wifi
            .as_ref()
            .is_some_and(|selected| selected.ssid_bytes == network.ssid_bytes);
        let already_connected = network.in_use
            || self
                .network_overview
                .as_ref()
                .and_then(|overview| overview.connected_ssid.as_deref())
                == Some(network.ssid.as_str());
        self.selected_network_name = Some(network.ssid.clone());
        self.selected_wifi = Some(network.clone());
        if !same_network {
            self.password.clear();
        }
        self.password_visible = false;
        self.connection = if already_connected {
            ConnectState::Connected
        } else {
            ConnectState::Idle
        };
        self.keyboard = KeyboardState::default();
        self.go_to(Step::WifiConnect, cx);
    }

    fn connect_wifi(&mut self, cx: &mut Context<Self>) {
        let Some(selected) = self.selected_wifi.as_ref() else {
            return;
        };
        let ssid = selected.ssid.clone();
        let ssid_bytes = selected.ssid_bytes.clone();
        let secured = selected.secured;
        let password = if secured {
            Some(self.password.clone())
        } else {
            None
        };
        if selected.secured && password.as_deref().is_none_or(str::is_empty) {
            self.connection = ConnectState::Failed(ConnectFailure::PasswordRejected);
            cx.notify();
            return;
        }

        self.connection = ConnectState::Connecting;
        self.connection_generation = self.connection_generation.wrapping_add(1);
        let generation = self.connection_generation;
        self.keyboard_visible = false;
        self.text_target = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = network::connect_wifi(&ssid_bytes, &ssid, password.as_deref()).await;
            let active_path = match result {
                Ok(path) => path,
                Err(_) => {
                    let _ = this.update(cx, |this, cx| {
                        if this.connection_generation != generation {
                            return;
                        }
                        this.connection = ConnectState::Failed(ConnectFailure::General);
                        cx.notify();
                    });
                    return;
                }
            };
            let still_current = this
                .update(cx, |this, _| this.connection_generation == generation)
                .unwrap_or(false);
            if !still_current {
                let _ = network::deactivate_connection(&active_path).await;
                return;
            }

            for _ in 0..50 {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                let still_current = this
                    .update(cx, |this, _| this.connection_generation == generation)
                    .unwrap_or(false);
                if !still_current {
                    return;
                }
                match network::active_connection_status(&active_path).await {
                    Ok((2, _)) => {
                        let overview = network::overview().await.ok();
                        let _ = this.update(cx, |this, cx| {
                            if this.connection_generation != generation {
                                return;
                            }
                            this.connection = ConnectState::Connected;
                            this.password.clear();
                            this.setup.network_name = Some(ssid.clone());
                            this.setup.network_kind = Some("wifi".to_string());
                            this.selected_network_name = Some(ssid.clone());
                            this.save_setup();
                            if let Some(overview) = overview {
                                this.network_overview = Some(overview);
                            }
                            cx.notify();
                        });
                        return;
                    }
                    Ok((4, 53)) => {
                        let _ = this.update(cx, |this, cx| {
                            if this.connection_generation != generation {
                                return;
                            }
                            this.connection =
                                ConnectState::Failed(ConnectFailure::NetworkUnavailable);
                            cx.notify();
                        });
                        return;
                    }
                    Ok((4, reason)) if [7, 9, 10, 11].contains(&reason) => {
                        let _ = this.update(cx, |this, cx| {
                            if this.connection_generation != generation {
                                return;
                            }
                            this.connection = ConnectState::Failed(if secured {
                                ConnectFailure::PasswordRejected
                            } else {
                                ConnectFailure::General
                            });
                            cx.notify();
                        });
                        return;
                    }
                    Ok((4, _)) | Err(_) => {
                        let _ = this.update(cx, |this, cx| {
                            if this.connection_generation != generation {
                                return;
                            }
                            this.connection = ConnectState::Failed(ConnectFailure::General);
                            cx.notify();
                        });
                        return;
                    }
                    _ => {}
                }
            }

            let _ = this.update(cx, |this, cx| {
                if this.connection_generation != generation {
                    return;
                }
                this.connection = ConnectState::Failed(ConnectFailure::General);
                cx.notify();
            });
        })
        .detach();
    }

    fn finish_setup(&mut self, cx: &mut Context<Self>) {
        if self.checking_network {
            return;
        }
        self.checking_network = true;
        self.review_error = false;
        self.review_generation = self.review_generation.wrapping_add(1);
        let generation = self.review_generation;
        let network_kind = self.selected_network_kind.clone();
        let network_name = self.selected_network_name.clone();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = network::overview().await;
            let _ = this.update(cx, |this, cx| {
                if this.step != Step::Review || this.review_generation != generation {
                    return;
                }
                this.checking_network = false;
                let connected = match result {
                    Ok(overview) => {
                        this.network_overview = Some(overview.clone());
                        overview.network_manager_available
                            && match network_kind.as_deref() {
                                Some("ethernet") => {
                                    overview.ethernet_carrier && overview.ethernet_connected
                                }
                                Some("wifi") => {
                                    overview.connected_ssid.as_deref() == network_name.as_deref()
                                }
                                _ => false,
                            }
                    }
                    Err(_) => false,
                };
                if connected {
                    this.commit_setup(cx);
                } else {
                    this.review_error = true;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn commit_setup(&mut self, cx: &mut Context<Self>) {
        self.setup.setup_completed = true;
        self.setup.node_name = Some(self.name.clone());
        if !self.save_setup() {
            self.setup.setup_completed = false;
            cx.notify();
            return;
        }
        self.transition_from_progress = self.step_number();
        self.transition_direction = 1.0;
        self.step = Step::Complete;
        self.keyboard_visible = false;
        self.text_target = None;
        cx.notify();

        let parent = self.parent.clone();
        let identity = self.identity.clone();
        let setup = self.setup.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(12))
                .await;
            let still_completing = this
                .update(cx, |onboarding, _| onboarding.step == Step::Complete)
                .unwrap_or(false);
            if still_completing {
                let _ = parent.update(cx, |root, cx| {
                    root.finish_onboarding(identity, setup, cx);
                });
            }
        })
        .detach();
    }

    fn continue_to_node(&mut self, cx: &mut Context<Self>) {
        let identity = self.identity.clone();
        let setup = self.setup.clone();
        let _ = self.parent.update(cx, |root, cx| {
            root.finish_onboarding(identity, setup, cx);
        });
    }

    fn activate_text_field(&mut self, target: TextTarget, cx: &mut Context<Self>) {
        self.text_target = Some(target);
        self.keyboard_visible = true;
        cx.notify();
    }

    fn handle_key(&mut self, key: Key, cx: &mut Context<Self>) {
        match key {
            Key::Character(character) => self.insert_text(
                &self
                    .keyboard
                    .label(Key::Character(character), self.locale().text().done),
            ),
            Key::Shift => self.keyboard.shift = !self.keyboard.shift,
            Key::Caps => self.keyboard.caps_lock = !self.keyboard.caps_lock,
            Key::Backspace => self.erase_character(),
            Key::Space => self.insert_text(" "),
            Key::Symbols => self.keyboard.symbols = true,
            Key::Letters => self.keyboard.symbols = false,
            Key::Done => {
                self.keyboard_visible = false;
                self.text_target = None;
            }
        }
        cx.notify();
    }

    fn insert_text(&mut self, text: &str) {
        match self.text_target {
            Some(TextTarget::NodeName) => {
                if self.name.chars().count() + text.chars().count() <= 40 {
                    self.name.push_str(text);
                    self.validation_error = false;
                }
            }
            Some(TextTarget::Password) => {
                if self.password.chars().count() + text.chars().count() <= 128 {
                    self.password.push_str(text);
                }
            }
            None => {}
        }
        self.keyboard.shift = false;
    }

    fn erase_character(&mut self) {
        match self.text_target {
            Some(TextTarget::NodeName) => {
                self.name.pop();
            }
            Some(TextTarget::Password) => {
                self.password.pop();
            }
            None => {}
        }
    }

    fn handle_physical_key(&mut self, event: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        let Some(target) = self.text_target else {
            return;
        };
        if event.keystroke.modifiers.control
            || event.keystroke.modifiers.alt
            || event.keystroke.modifiers.platform
        {
            return;
        }

        match event.keystroke.key.as_str() {
            "backspace" => self.erase_character(),
            "enter" => {
                self.keyboard_visible = false;
                self.text_target = None;
            }
            "space" => self.insert_text(" "),
            _ => {
                if let Some(character) = event.keystroke.key_char.as_deref() {
                    let text = if event.keystroke.modifiers.shift {
                        character.to_uppercase()
                    } else {
                        character.to_string()
                    };
                    if text.chars().count() == 1 && !text.chars().any(char::is_control) {
                        match target {
                            TextTarget::NodeName => {
                                if self.name.chars().count() < 40 {
                                    self.name.push_str(&text);
                                    self.validation_error = false;
                                }
                            }
                            TextTarget::Password => {
                                if self.password.chars().count() < 128 {
                                    self.password.push_str(&text);
                                }
                            }
                        }
                    }
                }
            }
        }
        cx.notify();
    }

    fn step_number(&self) -> usize {
        match self.step {
            Step::Welcome => 1,
            Step::Language => 2,
            Step::Name => 3,
            Step::Network | Step::WifiList | Step::WifiConnect => 4,
            Step::Review => 5,
            Step::Complete => 6,
        }
    }

    fn section_label(&self) -> &'static str {
        let text = self.locale().text();
        match self.step {
            Step::Welcome => text.section_welcome,
            Step::Language => text.section_language,
            Step::Name => text.section_name,
            Step::Network => text.section_network,
            Step::WifiList => text.section_wifi,
            Step::WifiConnect => text.section_password,
            Step::Review => text.section_review,
            Step::Complete => text.section_complete,
        }
    }

    fn render_header(&self) -> impl IntoElement {
        let progress = self.step_number();
        let previous_progress = self.transition_from_progress;
        let page_label = self.section_label();
        let active_offset = ((progress.saturating_sub(1)) as f32) * 24.0;
        let previous_offset = ((previous_progress.saturating_sub(1)) as f32) * 24.0;

        let label = div()
            .mt(px(10.))
            .ml(px(active_offset))
            .text_size(px(12.))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(rgb(MINT))
            .child(page_label);

        let label = if (active_offset - previous_offset).abs() > f32::EPSILON {
            label
                .with_animation(
                    format!("setup-section-label-{progress}"),
                    Animation::new(Duration::from_millis(380)),
                    move |element, delta| {
                        element.ml(px(
                            previous_offset + (active_offset - previous_offset) * delta
                        ))
                    },
                )
                .into_any_element()
        } else {
            label.into_any_element()
        };

        div()
            .flex()
            .items_start()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(9.))
                            .children((1..=6).map(|index| {
                                let previous_width =
                                    if index == previous_progress { 35. } else { 15. };
                                let next_width = if index == progress { 35. } else { 15. };
                                let bar = div().h(px(4.)).w(px(next_width)).rounded_full().bg(
                                    if index <= progress {
                                        rgb(MINT)
                                    } else {
                                        rgb(BORDER)
                                    },
                                );
                                if previous_width != next_width {
                                    bar.with_animation(
                                        format!("setup-progress-{index}-{progress}"),
                                        Animation::new(Duration::from_millis(380)),
                                        move |element, delta| {
                                            element.w(px(previous_width
                                                + (next_width - previous_width) * delta))
                                        },
                                    )
                                    .into_any_element()
                                } else {
                                    bar.into_any_element()
                                }
                            })),
                    )
                    .child(label),
            )
            .child(
                div()
                    .pt(px(1.))
                    .text_size(px(13.))
                    .text_color(rgb(MUTED))
                    .child(format!("{}  {:02}/06", self.locale().text().step, progress)),
            )
    }

    fn render_step(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        match self.step {
            Step::Welcome => self.render_welcome().into_any_element(),
            Step::Language => self.render_language(cx).into_any_element(),
            Step::Name => self.render_name(cx).into_any_element(),
            Step::Network => self.render_network(cx).into_any_element(),
            Step::WifiList => self.render_wifi_list(cx).into_any_element(),
            Step::WifiConnect => self.render_wifi_connect(cx).into_any_element(),
            Step::Review => self.render_review().into_any_element(),
            Step::Complete => self.render_complete().into_any_element(),
        }
    }

    fn render_welcome(&self) -> impl IntoElement {
        let text = self.locale().text();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(25.))
            .max_w(px(890.))
            .child(title(text.welcome_title))
            .child(body(text.welcome_body))
    }

    fn render_language(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.locale().text();
        div()
            .flex()
            .flex_col()
            .gap(px(20.))
            .max_w(px(900.))
            .child(title(text.language_title))
            .child(body(text.language_body))
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap(px(14.))
                    .children(Locale::all().map(|locale| {
                        let selected = self.locale() == locale;
                        let chosen = locale;
                        div()
                            .id(format!("language-{}", locale.code()))
                            .flex()
                            .items_center()
                            .justify_between()
                            .h(px(94.))
                            .px(px(24.))
                            .rounded(px(19.))
                            .border_1()
                            .border_color(if selected { rgb(MINT) } else { rgb(BORDER) })
                            .bg(if selected {
                                rgb(MINT).opacity(0.1)
                            } else {
                                rgb(SURFACE)
                            })
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(0x352A37)))
                            .child(
                                div()
                                    .text_size(px(23.))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(rgb(WHITE))
                                    .child(locale.native_name()),
                            )
                            .child(selection_mark(selected))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| this.choose_locale(chosen, cx)),
                            )
                    })),
            )
    }

    fn render_name(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.locale().text();
        let id = self.identity.id.to_string();
        let shown_name = if self.name.is_empty() {
            text.name_placeholder.to_string()
        } else {
            self.name.clone()
        };
        let name_color = if self.name.is_empty() {
            rgb(MUTED)
        } else {
            rgb(WHITE)
        };
        let mut fields = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .w_full()
            .max_w(px(920.))
            .child(title(text.name_title))
            .child(body(text.name_body))
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(86.))
                    .px(px(25.))
                    .rounded(px(18.))
                    .border_1()
                    .border_color(if self.text_target == Some(TextTarget::NodeName) {
                        rgb(MINT)
                    } else {
                        rgb(BORDER)
                    })
                    .bg(rgb(SURFACE))
                    .cursor_text()
                    .text_size(px(27.))
                    .text_color(name_color)
                    .child(shown_name)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.activate_text_field(TextTarget::NodeName, cx)
                        }),
                    ),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(MUTED))
                    .child(format!("{}  ·  {id}", text.node_id)),
            );
        if self.validation_error {
            fields = fields.child(error_text(text.name_required));
        }
        if self.persistence_error {
            fields = fields.child(error_text(text.setup_error));
        }
        let mut content = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(20.))
            .w_full()
            .child(fields);
        if self.keyboard_visible {
            content = content.child(keyboard::render(
                cx.entity(),
                self.keyboard,
                text.done,
                Self::handle_key,
            ));
        }
        content
    }

    fn render_network(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.locale().text();
        let overview = self.network_overview.clone().unwrap_or_default();
        let ethernet_enabled = overview.ethernet_carrier;
        let wifi_enabled = overview.wifi_available;
        let ethernet_selected = self.selected_network_kind.as_deref() == Some("ethernet");
        div()
            .flex()
            .flex_col()
            .gap(px(22.))
            .w_full()
            .max_w(px(1100.))
            .child(title(text.network_title))
            .child(body(text.network_body))
            .child(if let Some(ssid) = overview.connected_ssid.as_deref() {
                let ip = overview.ip_addresses.join("  ·  ");
                current_wifi_panel(text.current_wifi, text.connected, ssid, &ip).into_any_element()
            } else {
                div().into_any_element()
            })
            .child(
                div().flex().gap(px(20.)).children([
                    network_card(
                        NetworkIcon::Ethernet,
                        text.ethernet,
                        text.ethernet_body,
                        if ethernet_enabled {
                            if overview.ethernet_connected {
                                text.connected
                            } else {
                                text.cable_connected
                            }
                        } else {
                            text.cable_missing
                        },
                        ethernet_enabled,
                        ethernet_selected,
                        cx.listener(|this: &mut Onboarding, _, _, cx| {
                            this.selected_network_kind = Some("ethernet".to_string());
                            this.selected_network_name = Some("Ethernet".to_string());
                            cx.notify();
                        }),
                    )
                    .into_any_element(),
                    network_card(
                        NetworkIcon::Wifi,
                        text.wifi,
                        text.wifi_body,
                        if wifi_enabled {
                            overview
                                .connected_ssid
                                .as_deref()
                                .unwrap_or(text.wifi_ready)
                        } else {
                            text.adapter_missing
                        },
                        wifi_enabled,
                        self.selected_network_kind.as_deref() == Some("wifi"),
                        cx.listener(|this: &mut Onboarding, _, _, cx| this.open_wifi(cx)),
                    )
                    .into_any_element(),
                ]),
            )
            .child(if self.network_error {
                error_text(text.scan_failed).into_any_element()
            } else {
                div().into_any_element()
            })
    }

    fn render_wifi_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.locale().text();
        let rows = match &self.scanning {
            ScanState::NotStarted => vec![status_row(text.scanning).into_any_element()],
            ScanState::Scanning => vec![status_row(text.scanning).into_any_element()],
            ScanState::Empty => vec![status_row(text.scan_empty).into_any_element()],
            ScanState::Failed => vec![error_text(text.scan_failed).into_any_element()],
            ScanState::Results(networks) => networks
                .iter()
                .cloned()
                .map(|network| {
                    let selected = network.clone();
                    let current = network.in_use;
                    let secured = network.secured;
                    wifi_row(
                        network,
                        text.current_network,
                        if secured {
                            text.secured_network
                        } else {
                            text.open_network
                        },
                        cx.listener(move |this, _, _, cx| this.select_wifi(selected.clone(), cx)),
                        current,
                    )
                    .into_any_element()
                })
                .collect(),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .max_w(px(1000.))
            .child(title(text.wifi_title))
            .child(body(text.wifi_body_scan))
            .child(
                div()
                    .id("wifi-network-list")
                    .flex()
                    .flex_col()
                    .gap(px(9.))
                    .max_h(px(390.))
                    .overflow_y_scroll()
                    .children(rows),
            )
    }

    fn render_wifi_connect(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.locale().text();
        let Some(selected) = self.selected_wifi.as_ref() else {
            return div().child(error_text(text.scan_failed)).into_any_element();
        };
        let ssid = selected.ssid.clone();
        let secured = selected.secured;
        let in_use = selected.in_use;
        let mut content = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .w_full()
            .max_w(px(1360.))
            .child(title(text.password_title))
            .child(body(&ssid))
            .child(if in_use {
                status_row(text.current_network).into_any_element()
            } else if !secured {
                status_row(text.open_network).into_any_element()
            } else {
                div().into_any_element()
            });

        if secured && !in_use {
            let shown_password = if self.password_visible {
                if self.password.is_empty() {
                    text.password_placeholder.to_string()
                } else {
                    self.password.clone()
                }
            } else if self.password.is_empty() {
                text.password_placeholder.to_string()
            } else {
                "•".repeat(self.password.chars().count())
            };
            content = content.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(76.))
                    .px(px(23.))
                    .rounded(px(17.))
                    .border_1()
                    .border_color(if self.text_target == Some(TextTarget::Password) {
                        rgb(MINT)
                    } else {
                        rgb(BORDER)
                    })
                    .bg(rgb(SURFACE))
                    .cursor_text()
                    .text_size(px(22.))
                    .text_color(if self.password.is_empty() {
                        rgb(MUTED)
                    } else {
                        rgb(WHITE)
                    })
                    .child(shown_password)
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(MINT))
                            .child(if self.password_visible {
                                text.hide_password
                            } else {
                                text.show_password
                            })
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.password_visible = !this.password_visible;
                                    cx.notify();
                                }),
                            ),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.activate_text_field(TextTarget::Password, cx)
                        }),
                    ),
            );
        }

        match self.connection {
            ConnectState::Connecting => content = content.child(status_row(text.connecting)),
            ConnectState::Failed(ConnectFailure::PasswordRejected) => {
                content = content.child(error_text(text.password_failed))
            }
            ConnectState::Failed(ConnectFailure::NetworkUnavailable) => {
                content = content.child(error_text(text.network_unavailable))
            }
            ConnectState::Failed(ConnectFailure::General) => {
                content = content.child(error_text(text.connection_failed))
            }
            ConnectState::Connected => {
                content = content.child(status_row(text.connected));
            }
            ConnectState::Idle => {}
        }

        content = content.child(div().h(px(6.)));
        if self.keyboard_visible && self.text_target == Some(TextTarget::Password) {
            content = content.child(keyboard::render(
                cx.entity(),
                self.keyboard,
                text.done,
                Self::handle_key,
            ));
        }
        content.into_any_element()
    }

    fn render_review(&self) -> impl IntoElement {
        let text = self.locale().text();
        let language = self.locale().native_name();
        let name = self.name.clone();
        let id = self.identity.id.to_string();
        let network_name = self
            .selected_network_name
            .as_deref()
            .unwrap_or("—")
            .to_string();
        let network_status = if self.selected_network_kind.as_deref() == Some("ethernet") {
            if self
                .network_overview
                .as_ref()
                .is_some_and(|overview| overview.ethernet_connected)
            {
                text.connected
            } else {
                text.cable_connected
            }
        } else {
            text.connected
        };
        let mut content = div()
            .flex()
            .flex_col()
            .gap(px(19.))
            .max_w(px(900.))
            .child(title(text.review_title))
            .child(review_row(text.language, language))
            .child(review_row(text.node_name, &name))
            .child(review_row(text.node_id, &id))
            .child(review_row(text.network, &network_name))
            .child(review_row(text.connected, network_status));
        if let Some(overview) = &self.network_overview {
            if !overview.ip_addresses.is_empty() {
                content = content.child(review_row(
                    text.ip_address,
                    &overview.ip_addresses.join(", "),
                ));
            }
        }
        if self.persistence_error {
            content = content.child(error_text(text.setup_error));
        }
        if self.checking_network {
            content = content.child(status_row(text.checking_connection));
        }
        if self.review_error {
            content = content.child(error_text(text.connection_lost));
        }
        content
    }

    fn render_complete(&self) -> impl IntoElement {
        let text = self.locale().text();
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(23.))
            .max_w(px(920.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(84.))
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(MINT))
                    .child(div().text_size(px(40.)).text_color(rgb(MINT)).child("✓"))
                    .with_animation(
                        "setup-complete-mark",
                        Animation::new(Duration::from_millis(700)),
                        |element, delta| element.opacity(0.4 + delta * 0.6),
                    ),
            )
            .child(title(text.complete_title))
            .child(body(text.complete_body))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(rgb(MINT))
                    .child(self.name.clone()),
            )
    }

    fn render_navigation(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let text = self.locale().text();
        let back = || {
            secondary_button(text.back, cx.listener(|this, _, _, cx| this.back(cx)))
                .into_any_element()
        };
        let group = |buttons: Vec<gpui::AnyElement>| {
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .children(buttons)
                .into_any_element()
        };
        match self.step {
            Step::Welcome => primary_button(
                text.start,
                true,
                cx.listener(|this, _, _, cx| this.next(cx)),
            )
            .into_any_element(),
            Step::Language | Step::Name => group(vec![
                back(),
                primary_button(
                    text.continue_label,
                    true,
                    cx.listener(|this, _, _, cx| this.next(cx)),
                )
                .into_any_element(),
            ]),
            Step::Network => {
                let overview = self.network_overview.as_ref();
                let ethernet_ready = overview.is_some_and(|info| info.ethernet_carrier);
                let existing_wifi = overview.and_then(|info| info.connected_ssid.as_ref());
                if self.selected_network_kind.as_deref() == Some("ethernet") && ethernet_ready {
                    group(vec![
                        back(),
                        primary_button(
                            text.use_ethernet,
                            true,
                            cx.listener(|this, _, _, cx| this.next(cx)),
                        )
                        .into_any_element(),
                    ])
                } else if existing_wifi.is_some() {
                    group(vec![
                        back(),
                        secondary_button(
                            text.choose_another_network,
                            cx.listener(|this, _, _, cx| this.open_wifi(cx)),
                        )
                        .into_any_element(),
                        primary_button(
                            text.continue_with_wifi,
                            true,
                            cx.listener(|this, _, _, cx| this.continue_with_connected_wifi(cx)),
                        )
                        .into_any_element(),
                    ])
                } else if ethernet_ready {
                    group(vec![
                        back(),
                        primary_button(
                            text.use_ethernet,
                            true,
                            cx.listener(|this, _, _, cx| this.next(cx)),
                        )
                        .into_any_element(),
                    ])
                } else {
                    let wifi_available = overview.is_some_and(|info| info.wifi_available);
                    group(vec![
                        back(),
                        primary_button(
                            text.choose_wifi,
                            wifi_available,
                            cx.listener(|this, _, _, cx| this.open_wifi(cx)),
                        )
                        .into_any_element(),
                    ])
                }
            }
            Step::WifiList => group(vec![
                back(),
                secondary_button(
                    text.refresh,
                    cx.listener(|this, _, _, cx| this.start_scan(cx)),
                )
                .into_any_element(),
            ]),
            Step::WifiConnect => {
                let connecting = self.connection == ConnectState::Connecting;
                let connected = self.connection == ConnectState::Connected;
                group(vec![
                    back(),
                    primary_button(
                        if connected {
                            text.continue_label
                        } else if connecting {
                            text.connecting
                        } else {
                            text.connect
                        },
                        !connecting,
                        cx.listener(|this, _, _, cx| {
                            if this.connection == ConnectState::Connected {
                                this.next(cx);
                            } else {
                                this.connect_wifi(cx);
                            }
                        }),
                    )
                    .into_any_element(),
                ])
            }
            Step::Review => group(vec![
                back(),
                primary_button(
                    text.finish,
                    !self.checking_network,
                    cx.listener(|this, _, _, cx| this.next(cx)),
                )
                .into_any_element(),
            ]),
            Step::Complete => primary_button(
                text.continue_to_node,
                true,
                cx.listener(|this, _, _, cx| this.continue_to_node(cx)),
            )
            .into_any_element(),
        }
    }

    fn render_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut left = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .text_size(px(12.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(rgb(MUTED))
            .child(format!("v{}", env!("CARGO_PKG_VERSION")));
        if self.persistence_error {
            left = left.child(error_text(self.locale().text().setup_error));
        }
        div()
            .flex()
            .items_center()
            .justify_between()
            .min_h(px(82.))
            .gap(px(20.))
            .border_t_1()
            .border_color(rgb(BORDER).opacity(0.8))
            .pt(px(14.))
            .child(left)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .child(self.render_navigation(cx))
                    .with_animation(
                        format!("onboarding-actions-{:?}", self.step),
                        Animation::new(Duration::from_millis(260)),
                        |element, delta| element.opacity(0.72 + delta * 0.28),
                    ),
            )
    }
}

impl Render for Onboarding {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let step = self.step;
        let direction = self.transition_direction;
        div()
            .id("prisma-onboarding")
            .flex()
            .flex_col()
            .size_full()
            .gap(px(22.))
            .relative()
            .overflow_hidden()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(WHITE))
            .p(px(50.))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                this.handle_physical_key(event, cx);
            }))
            .child(self.render_header())
            .child(
                div()
                    .id("onboarding-step-scroll")
                    .relative()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.render_step(cx))
                            .with_animation(
                                format!("onboarding-transition-{step:?}"),
                                Animation::new(Duration::from_millis(460)),
                                move |element, delta| {
                                    element
                                        .ml(px(direction * (1.0 - delta) * 54.0))
                                        .opacity(0.35 + delta * 0.65)
                                },
                            ),
                    ),
            )
            .child(self.render_footer(cx))
    }
}

fn title(value: &'static str) -> impl IntoElement {
    div()
        .text_size(px(48.))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(WHITE))
        .child(value)
}

fn body(value: &str) -> impl IntoElement {
    div()
        .max_w(px(760.))
        .text_size(px(19.))
        .line_height(px(29.))
        .text_color(rgb(MUTED))
        .child(value.to_string())
}

fn primary_button(
    label: &'static str,
    enabled: bool,
    on_click: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .min_w(px(190.))
        .h(px(58.))
        .px(px(25.))
        .rounded(px(16.))
        .bg(if enabled {
            rgb(MINT)
        } else {
            rgb(MINT).opacity(0.22)
        })
        .text_size(px(17.))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(if enabled { rgb(BACKGROUND) } else { rgb(MUTED) })
        .cursor_pointer()
        .hover(|style| style.bg(rgb(0x6BE1C2)))
        .child(label)
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            if enabled {
                on_click(event, window, cx);
            }
        })
}

fn secondary_button(
    label: &'static str,
    on_click: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .min_w(px(130.))
        .h(px(58.))
        .px(px(22.))
        .rounded(px(16.))
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(SURFACE))
        .text_size(px(16.))
        .text_color(rgb(WHITE))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(0x352A37)))
        .child(label)
        .on_mouse_down(MouseButton::Left, on_click)
}

fn selection_mark(selected: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(23.))
        .rounded_full()
        .border_1()
        .border_color(if selected { rgb(MINT) } else { rgb(MUTED) })
        .bg(if selected {
            rgb(MINT)
        } else {
            rgb(BACKGROUND).opacity(0.0)
        })
        .child(if selected { "✓" } else { "" })
        .text_size(px(14.))
        .text_color(rgb(BACKGROUND))
}

fn error_text(value: &'static str) -> impl IntoElement {
    div()
        .px(px(17.))
        .py(px(12.))
        .rounded(px(13.))
        .bg(rgb(0x7E3E49).opacity(0.22))
        .border_1()
        .border_color(rgb(0xA9606A).opacity(0.55))
        .text_size(px(15.))
        .text_color(rgb(0xF0B3B1))
        .child(value)
}

fn status_row(value: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .h(px(56.))
        .px(px(18.))
        .rounded(px(14.))
        .bg(rgb(SURFACE))
        .text_size(px(15.))
        .text_color(rgb(MUTED))
        .child(value)
}

fn network_card(
    icon: NetworkIcon,
    title: &'static str,
    description: &'static str,
    status: &str,
    enabled: bool,
    selected: bool,
    on_click: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .w(px(420.))
        .min_h(px(245.))
        .p(px(24.))
        .rounded(px(20.))
        .border_1()
        .border_color(if selected {
            rgb(MINT)
        } else if enabled {
            rgb(BORDER)
        } else {
            rgb(BORDER).opacity(0.45)
        })
        .bg(if selected {
            rgb(MINT).opacity(0.1)
        } else {
            rgb(SURFACE).opacity(if enabled { 1.0 } else { 0.55 })
        })
        .text_color(if enabled { rgb(WHITE) } else { rgb(MUTED) })
        .cursor_pointer()
        .when(enabled, |this| {
            this.hover(|style| style.bg(rgb(0x352A37)))
                .on_mouse_down(MouseButton::Left, on_click)
        })
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(48.))
                .rounded(px(14.))
                .bg(if enabled {
                    rgb(MINT).opacity(0.14)
                } else {
                    rgb(BORDER).opacity(0.3)
                })
                .text_color(if enabled { rgb(MINT) } else { rgb(MUTED) })
                .child(network_icon(icon, enabled)),
        )
        .child(
            div()
                .text_size(px(22.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(15.))
                .line_height(px(22.))
                .text_color(rgb(MUTED))
                .child(description.to_string()),
        )
        .child(
            div()
                .mt_auto()
                .text_size(px(13.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(if enabled { rgb(MINT) } else { rgb(MUTED) })
                .child(status.to_string()),
        )
}

fn current_wifi_panel(
    heading: &'static str,
    connected_label: &'static str,
    ssid: &str,
    ip_address: &str,
) -> impl IntoElement {
    let mut details = div()
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(MINT))
                .child(heading),
        )
        .child(
            div()
                .text_size(px(22.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(WHITE))
                .child(ssid.to_string()),
        );
    if !ip_address.is_empty() {
        details = details.child(
            div()
                .text_size(px(13.))
                .text_color(rgb(MUTED))
                .child(ip_address.to_string()),
        );
    }
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(20.))
        .w_full()
        .px(px(24.))
        .py(px(20.))
        .rounded(px(18.))
        .border_1()
        .border_color(rgb(MINT).opacity(0.42))
        .bg(rgb(MINT).opacity(0.075))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(17.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(48.))
                        .rounded(px(14.))
                        .bg(rgb(MINT).opacity(0.13))
                        .child(network_icon(NetworkIcon::Wifi, true)),
                )
                .child(details),
        )
        .child(
            div()
                .px(px(13.))
                .py(px(7.))
                .rounded_full()
                .bg(rgb(MINT).opacity(0.13))
                .text_size(px(13.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(MINT))
                .child(connected_label),
        )
}

#[derive(Clone, Copy)]
enum NetworkIcon {
    Ethernet,
    Wifi,
}

fn network_icon(icon: NetworkIcon, enabled: bool) -> impl IntoElement {
    let data = match icon {
        NetworkIcon::Ethernet => ETHERNET_ICON,
        NetworkIcon::Wifi => WIFI_ICON,
    };
    svg()
        .size(px(29.))
        .data(data.as_bytes())
        .text_color(if enabled { rgb(MINT) } else { rgb(MUTED) })
}

fn wifi_row(
    network: WifiNetwork,
    current_label: &'static str,
    security_label: &'static str,
    on_click: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
    current: bool,
) -> impl IntoElement {
    let label = network.ssid.clone();
    let strength = format!("{}%", network.strength);
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(65.))
        .px(px(18.))
        .rounded(px(14.))
        .border_1()
        .border_color(if current {
            rgb(MINT).opacity(0.6)
        } else {
            rgb(BORDER)
        })
        .bg(if current {
            rgb(MINT).opacity(0.08)
        } else {
            rgb(SURFACE)
        })
        .cursor_pointer()
        .hover(|style| style.bg(rgb(0x352A37)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(security_icon(network.secured))
                .child(div().text_size(px(17.)).text_color(rgb(WHITE)).child(label))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(MUTED))
                        .child(security_label),
                )
                .when(current, |this| {
                    this.child(
                        div()
                            .px(px(10.))
                            .py(px(4.))
                            .rounded_full()
                            .bg(rgb(MINT).opacity(0.14))
                            .text_size(px(11.))
                            .text_color(rgb(MINT))
                            .child(current_label),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(signal_bars(network.strength))
                .text_size(px(13.))
                .text_color(rgb(MUTED))
                .child(strength),
        )
        .on_mouse_down(MouseButton::Left, on_click)
}

fn security_icon(secured: bool) -> impl IntoElement {
    let data = if secured { LOCK_ICON } else { OPEN_ICON };
    svg()
        .size(px(17.))
        .data(data.as_bytes())
        .text_color(rgb(MINT))
}

fn signal_bars(strength: u8) -> impl IntoElement {
    div()
        .flex()
        .items_end()
        .gap(px(2.))
        .h(px(14.))
        .children((0..4).map(|index| {
            let threshold = ((index + 1) * 25) as u8;
            div()
                .w(px(3.))
                .h(px(4. + (index as f32 * 3.)))
                .rounded(px(1.))
                .bg(if strength >= threshold {
                    rgb(MINT)
                } else {
                    rgb(BORDER)
                })
        }))
}

fn review_row(label: &'static str, value: &str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(58.))
        .px(px(18.))
        .rounded(px(13.))
        .bg(rgb(SURFACE))
        .child(div().text_size(px(15.)).text_color(rgb(MUTED)).child(label))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(WHITE))
                .child(value.to_string()),
        )
}
