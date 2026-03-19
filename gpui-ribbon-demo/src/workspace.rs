use gpui::*;

use gpui_ribbon::{CommandRegistry, Ribbon, RibbonModel};

use crate::model_tree::ModelTree;
use crate::property_panel::PropertyPanel;
use crate::status_bar::StatusBar;
use crate::viewport::Viewport;

/// The root workspace view that composes all panels.
pub struct AppWorkspace {
    ribbon: Entity<Ribbon>,
    model_tree: Entity<ModelTree>,
    viewport: Entity<Viewport>,
    property_panel: Entity<PropertyPanel>,
    status_bar: Entity<StatusBar>,
}

impl AppWorkspace {
    pub fn new(
        ribbon_model: RibbonModel,
        registry: CommandRegistry,
        cx: &mut Context<Self>,
    ) -> Self {
        let ribbon = cx.new(|_cx| {
            let mut r = Ribbon::new(ribbon_model, registry.clone(), "GPUI EM Simulator");

            // Register contextual tab predicates
            r.register_context_predicate("geo_tools", |ctx| {
                ctx.selection_kind.as_ref().map(|s| s.as_ref()) == Some("geometry")
            });
            r.register_context_predicate("mesh_tools", |ctx| {
                ctx.selection_kind.as_ref().map(|s| s.as_ref()) == Some("mesh")
            });
            r.register_context_predicate("result_tools", |ctx| {
                ctx.selection_kind.as_ref().map(|s| s.as_ref()) == Some("results")
            });

            r
        });

        let model_tree = cx.new(|_cx| ModelTree::new());
        let viewport = cx.new(|_cx| Viewport::new());
        let property_panel = cx.new(|_cx| {
            let mut p = PropertyPanel::new();
            p.selected_name = Some("Waveguide Body".into());
            p
        });
        let status_bar = cx.new(|_cx| StatusBar::new());

        Self {
            ribbon,
            model_tree,
            viewport,
            property_panel,
            status_bar,
        }
    }
}

impl Render for AppWorkspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x1e1e1e))
            // Ribbon at top
            .child(self.ribbon.clone())
            // Main content area
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .overflow_hidden()
                    // Left: Model Tree
                    .child(self.model_tree.clone())
                    // Center: Viewport
                    .child(self.viewport.clone())
                    // Right: Property Panel
                    .child(self.property_panel.clone()),
            )
            // Status Bar at bottom
            .child(self.status_bar.clone())
    }
}
