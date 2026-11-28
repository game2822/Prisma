use std::path::PathBuf;

use gpui::{AppContext, Context, Entity, FocusHandle, Render, Window, div, prelude::*};
use prisma_node_core::{NodeIdentity, NodeState, SetupConfiguration};

use crate::{onboarding::Onboarding, screen::NodeScreen};

pub struct AppRoot {
    identity: NodeIdentity,
    setup: SetupConfiguration,
    setup_path: PathBuf,
    identity_path: PathBuf,
    node_state: NodeState,
    demo_mode: bool,
    onboarding: Option<Entity<Onboarding>>,
    node_screen: Option<Entity<NodeScreen>>,
    focus_handle: FocusHandle,
}

impl AppRoot {
    pub fn new(
        identity: NodeIdentity,
        setup: SetupConfiguration,
        setup_path: PathBuf,
        identity_path: PathBuf,
        node_state: NodeState,
        demo_mode: bool,
        focus_handle: FocusHandle,
    ) -> Self {
        Self {
            identity,
            setup,
            setup_path,
            identity_path,
            node_state,
            demo_mode,
            onboarding: None,
            node_screen: None,
            focus_handle,
        }
    }

    pub fn finish_onboarding(
        &mut self,
        identity: NodeIdentity,
        setup: SetupConfiguration,
        cx: &mut Context<Self>,
    ) {
        self.identity = identity;
        self.setup = setup;
        self.onboarding = None;
        self.node_screen = None;
        cx.notify();
    }

    fn onboarding_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Onboarding> {
        if let Some(onboarding) = &self.onboarding {
            return onboarding.clone();
        }

        window.focus(&self.focus_handle, cx);
        let parent = cx.entity().downgrade();
        let identity = self.identity.clone();
        let setup = self.setup.clone();
        let setup_path = self.setup_path.clone();
        let identity_path = self.identity_path.clone();
        let focus_handle = self.focus_handle.clone();
        let onboarding = cx.new(|_| {
            Onboarding::new(
                identity,
                setup,
                setup_path,
                identity_path,
                parent,
                focus_handle,
            )
        });
        self.onboarding = Some(onboarding.clone());
        onboarding
    }

    fn node_screen_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<NodeScreen> {
        if let Some(node_screen) = &self.node_screen {
            return node_screen.clone();
        }

        window.focus(&self.focus_handle, cx);
        let identity = self.identity.clone();
        let state = if self.demo_mode {
            self.node_state
        } else {
            NodeState::WaitingForController
        };
        let demo_mode = self.demo_mode;
        let focus_handle = self.focus_handle.clone();
        let network_name = self.setup.network_name.clone();
        let network_kind = self.setup.network_kind.clone();
        let node_screen = cx.new(|_| {
            NodeScreen::new(
                identity,
                state,
                network_name,
                network_kind,
                demo_mode,
                focus_handle,
            )
        });
        self.node_screen = Some(node_screen.clone());
        node_screen
    }
}

impl Render for AppRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let child = if self.setup.setup_completed {
            self.node_screen_view(window, cx).into_any_element()
        } else {
            self.onboarding_view(window, cx).into_any_element()
        };
        div().size_full().child(child)
    }
}
