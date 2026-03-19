use gpui::*;
use gpui_ribbon::*;

use crate::commands::register_demo_commands;
use crate::ribbon_config::build_demo_ribbon_model;

/// The demo commands and their registration.
pub fn create_demo_registry() -> CommandRegistry {
    let mut registry = CommandRegistry::new();
    register_demo_commands(&mut registry);
    registry
}

/// Build the full ribbon model for the ANSYS-style demo.
pub fn create_demo_ribbon() -> RibbonModel {
    build_demo_ribbon_model()
}
