mod app;
mod commands;
mod model_tree;
mod property_panel;
mod ribbon_config;
mod status_bar;
mod viewport;
mod workspace;

use gpui::*;
use gpui_ribbon::set_ribbon_theme;
use gpui_ribbon::RibbonTheme;

use crate::app::{create_demo_registry, create_demo_ribbon};
use crate::workspace::AppWorkspace;

fn main() {
    Application::new().run(|cx: &mut App| {
        // Set the ANSYS-blue theme globally
        set_ribbon_theme(cx, RibbonTheme::ansys_blue());

        let registry = create_demo_registry();
        let ribbon_model = create_demo_ribbon();

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(100.0), px(100.0)),
                    size: size(px(1400.0), px(900.0)),
                })),
                titlebar: Some(TitlebarOptions {
                    title: Some("GPUI EM Simulator".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_window, cx| cx.new(|cx| AppWorkspace::new(ribbon_model, registry, cx)),
        )
        .unwrap();
    });
}
