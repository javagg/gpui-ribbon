use gpui::*;

use gpui_ribbon::theme::ribbon_theme_or_default;

/// Placeholder 3D viewport in the center of the workspace.
pub struct Viewport;

impl Viewport {
    pub fn new() -> Self {
        Self
    }
}

impl Render for Viewport {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ribbon_theme_or_default(cx);

        div()
            .flex_1()
            .h_full()
            .bg(rgb(0x1a1a2e))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div().flex().flex_col().items_center().gap(px(16.0))
                    // Grid lines (decorative)
                    .child(
                        div()
                            .w(px(300.0))
                            .h(px(200.0))
                            .border_1()
                            .border_color(rgb(0x2a2a4a))
                            .rounded(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div().flex().flex_col().items_center().gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(24.0))
                                            .text_color(Hsla::from(rgb(0x4a4a6a)))
                                            .child("⬡"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .text_color(Hsla::from(rgb(0x4a4a6a)))
                                            .child("3D Viewport"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.0))
                                            .text_color(Hsla::from(rgb(0x3a3a5a)))
                                            .child("Electromagnetic Simulation"),
                                    ),
                            ),
                    )
                    // Axes indicator
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(16.0))
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(Hsla::from(rgb(0xff4444)))
                                    .child("X →"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(Hsla::from(rgb(0x44ff44)))
                                    .child("Y ↑"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(Hsla::from(rgb(0x4444ff)))
                                    .child("Z ⊙"),
                            ),
                    ),
            )
    }
}
