use gpui::*;

use gpui_ribbon::theme::ribbon_theme_or_default;

/// Status bar at the bottom of the workspace.
pub struct StatusBar {
    pub message: SharedString,
    pub coordinates: SharedString,
    pub element_count: usize,
    pub node_count: usize,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            message: "Ready".into(),
            coordinates: "X: 0.00  Y: 0.00  Z: 0.00".into(),
            element_count: 12480,
            node_count: 6320,
        }
    }
}

impl Render for StatusBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ribbon_theme_or_default(cx);

        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(22.0))
            .w_full()
            .bg(rgb(0x007acc))
            .px(px(8.0))
            .gap(px(16.0))
            // Status message
            .child(
                div()
                    .text_size(px(11.0))
                    .text_color(gpui::white())
                    .child(self.message.clone()),
            )
            .child(div().flex_1())
            // Element/Node count
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(Hsla::from(rgb(0xd0e8ff)))
                    .child(format!("Elements: {}  Nodes: {}", self.element_count, self.node_count)),
            )
            // Separator
            .child(
                div()
                    .w(px(1.0))
                    .h(px(14.0))
                    .bg(Hsla::from(rgb(0x3399dd))),
            )
            // Coordinates
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(Hsla::from(rgb(0xd0e8ff)))
                    .child(self.coordinates.clone()),
            )
    }
}
