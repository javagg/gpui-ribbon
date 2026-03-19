use gpui::*;

use gpui_ribbon::theme::ribbon_theme_or_default;

/// Property panel on the right side of the workspace.
pub struct PropertyPanel {
    pub selected_name: Option<SharedString>,
    pub properties: Vec<(SharedString, SharedString)>,
}

impl PropertyPanel {
    pub fn new() -> Self {
        Self {
            selected_name: None,
            properties: vec![
                ("Type".into(), "Waveguide".into()),
                ("Material".into(), "Copper".into()),
                ("Length".into(), "50.0 mm".into()),
                ("Width".into(), "22.86 mm".into()),
                ("Height".into(), "10.16 mm".into()),
                ("Frequency".into(), "10 GHz".into()),
                ("Mode".into(), "TE10".into()),
                ("Loss Tangent".into(), "0.0001".into()),
            ],
        }
    }
}

impl Render for PropertyPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ribbon_theme_or_default(cx);

        let mut panel = div()
            .flex()
            .flex_col()
            .w(px(240.0))
            .h_full()
            .bg(rgb(0x252526))
            .border_l_1()
            .border_color(theme.border)
            .overflow_hidden();

        // Header
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .px(px(8.0))
                .h(px(28.0))
                .border_b_1()
                .border_color(theme.border)
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(theme.group_label_text)
                        .font_weight(FontWeight::BOLD)
                        .child("PROPERTIES"),
                ),
        );

        // Selected object name
        if let Some(name) = &self.selected_name {
            panel = panel.child(
                div()
                    .px(px(8.0))
                    .py(px(6.0))
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme.tab_active_text)
                            .font_weight(FontWeight::BOLD)
                            .child(name.clone()),
                    ),
            );
        }

        // Property rows
        for (key, value) in &self.properties {
            panel = panel.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .px(px(8.0))
                    .py(px(4.0))
                    .border_b_1()
                    .border_color(rgb(0x2d2d30))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(11.0))
                            .text_color(theme.group_label_text)
                            .child(key.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(11.0))
                            .text_color(theme.button_text)
                            .child(value.clone()),
                    ),
            );
        }

        panel
    }
}
