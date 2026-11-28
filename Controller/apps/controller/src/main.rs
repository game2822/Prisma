mod app;

use app::ControllerAppRoot;
use gpui::{App, AppContext, Bounds, WindowBounds, WindowOptions, px, size};
use tracing_subscriber::EnvFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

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
            cx.new(|cx| ControllerAppRoot::new(cx.focus_handle()))
        })
        .expect("failed to open Prisma Controller window");
    });
}
