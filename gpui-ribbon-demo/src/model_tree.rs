use gpui::*;

use gpui_ribbon::theme::ribbon_theme_or_default;

/// A placeholder model tree panel for the left side of the workspace.
pub struct ModelTree {
    /// Currently selected item index.
    selected_index: Option<usize>,
    /// Items in the tree.
    items: Vec<TreeItem>,
}

struct TreeItem {
    label: SharedString,
    indent: usize,
    is_expanded: bool,
    item_type: TreeItemType,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TreeItemType {
    Project,
    GeometryFolder,
    GeometryItem,
    MaterialFolder,
    MaterialItem,
    BoundaryFolder,
    BoundaryItem,
    MeshFolder,
    MeshItem,
    ResultsFolder,
    ResultsItem,
}

impl ModelTree {
    pub fn new() -> Self {
        Self {
            selected_index: None,
            items: vec![
                TreeItem { label: "EM Simulation Project".into(), indent: 0, is_expanded: true, item_type: TreeItemType::Project },
                TreeItem { label: "📂 Geometry".into(), indent: 1, is_expanded: true, item_type: TreeItemType::GeometryFolder },
                TreeItem { label: "  Waveguide Body".into(), indent: 2, is_expanded: false, item_type: TreeItemType::GeometryItem },
                TreeItem { label: "  Port 1".into(), indent: 2, is_expanded: false, item_type: TreeItemType::GeometryItem },
                TreeItem { label: "  Port 2".into(), indent: 2, is_expanded: false, item_type: TreeItemType::GeometryItem },
                TreeItem { label: "📂 Materials".into(), indent: 1, is_expanded: true, item_type: TreeItemType::MaterialFolder },
                TreeItem { label: "  Copper".into(), indent: 2, is_expanded: false, item_type: TreeItemType::MaterialItem },
                TreeItem { label: "  FR-4".into(), indent: 2, is_expanded: false, item_type: TreeItemType::MaterialItem },
                TreeItem { label: "  Air".into(), indent: 2, is_expanded: false, item_type: TreeItemType::MaterialItem },
                TreeItem { label: "📂 Boundary Conditions".into(), indent: 1, is_expanded: true, item_type: TreeItemType::BoundaryFolder },
                TreeItem { label: "  PEC Wall".into(), indent: 2, is_expanded: false, item_type: TreeItemType::BoundaryItem },
                TreeItem { label: "  Radiation".into(), indent: 2, is_expanded: false, item_type: TreeItemType::BoundaryItem },
                TreeItem { label: "  Wave Port 1".into(), indent: 2, is_expanded: false, item_type: TreeItemType::BoundaryItem },
                TreeItem { label: "📂 Mesh".into(), indent: 1, is_expanded: true, item_type: TreeItemType::MeshFolder },
                TreeItem { label: "  Mesh Settings".into(), indent: 2, is_expanded: false, item_type: TreeItemType::MeshItem },
                TreeItem { label: "📂 Results".into(), indent: 1, is_expanded: true, item_type: TreeItemType::ResultsFolder },
                TreeItem { label: "  S-Parameters".into(), indent: 2, is_expanded: false, item_type: TreeItemType::ResultsItem },
                TreeItem { label: "  E-Field".into(), indent: 2, is_expanded: false, item_type: TreeItemType::ResultsItem },
                TreeItem { label: "  H-Field".into(), indent: 2, is_expanded: false, item_type: TreeItemType::ResultsItem },
            ],
        }
    }

    pub fn selected_type(&self) -> Option<TreeItemType> {
        self.selected_index
            .and_then(|idx| self.items.get(idx))
            .map(|item| item.item_type.clone())
    }
}

impl Render for ModelTree {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = ribbon_theme_or_default(cx);
        let selected = self.selected_index;

        let mut tree = div()
            .flex()
            .flex_col()
            .w(px(240.0))
            .h_full()
            .bg(rgb(0x252526))
            .border_r_1()
            .border_color(theme.border)
            .overflow_hidden()
            .py(px(4.0));

        // Header
        tree = tree.child(
            div()
                .flex()
                .items_center()
                .px(px(8.0))
                .h(px(24.0))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(theme.group_label_text)
                        .font_weight(FontWeight::BOLD)
                        .child("MODEL TREE"),
                ),
        );

        for (idx, item) in self.items.iter().enumerate() {
            let is_selected = selected == Some(idx);
            let indent_px = (item.indent as f32) * 12.0;

            tree = tree.child(
                div()
                    .id(ElementId::Integer(idx as u64))
                    .flex()
                    .items_center()
                    .h(px(22.0))
                    .pl(px(8.0 + indent_px))
                    .pr(px(4.0))
                    .cursor_pointer()
                    .bg(if is_selected {
                        theme.button_pressed
                    } else {
                        gpui::transparent_black()
                    })
                    .hover(|s| s.bg(theme.button_hover))
                    .on_click(cx.listener(move |this, _, _, _cx| {
                        this.selected_index = Some(idx);
                    }))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(if is_selected {
                                gpui::white()
                            } else {
                                theme.button_text
                            })
                            .child(item.label.clone()),
                    ),
            );
        }

        tree
    }
}
