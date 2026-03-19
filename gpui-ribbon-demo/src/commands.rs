use gpui_ribbon::{Command, CommandRegistry};

macro_rules! cmd {
    ($id:expr, $title:expr, $cat:expr) => {
        Command::new($id, $title)
            .category($cat)
            .on_execute(|_ctx| {
                println!("[Command] {}: {}", $cat, $title);
            })
    };
    ($id:expr, $title:expr, $cat:expr, $shortcut:expr) => {
        Command::new($id, $title)
            .category($cat)
            .shortcut($shortcut)
            .on_execute(|_ctx| {
                println!("[Command] {}: {} ({})", $cat, $title, $shortcut);
            })
    };
}

pub fn register_demo_commands(registry: &mut CommandRegistry) {
    // === Home / File ===
    registry.register(cmd!("file.new", "New", "File", "Ctrl+N"));
    registry.register(cmd!("file.open", "Open", "File", "Ctrl+O"));
    registry.register(cmd!("file.save", "Save", "File", "Ctrl+S"));
    registry.register(cmd!("file.export", "Export", "File"));

    // === Home / Edit ===
    registry.register(cmd!("edit.undo", "Undo", "Edit", "Ctrl+Z"));
    registry.register(cmd!("edit.redo", "Redo", "Edit", "Ctrl+Y"));

    // === Home / Selection ===
    registry.register(cmd!("select.geometry", "Geometry", "Selection"));
    registry.register(cmd!("select.mesh", "Mesh", "Selection"));
    registry.register(cmd!("select.probe", "Probe", "Selection"));
    registry.register(cmd!("select.clear", "Clear", "Selection"));

    // === Home / Quick View ===
    registry.register(cmd!("view.fit", "Fit View", "View", "F"));
    registry.register(cmd!("view.isolate", "Isolate", "View"));
    registry.register(cmd!("view.hide", "Hide", "View"));
    registry.register(cmd!("view.show_all", "Show All", "View"));
    registry.register(cmd!("view.section_toggle", "Section", "View"));

    // === Home / Workflow ===
    registry.register(cmd!("stage.model", "Model", "Workflow"));
    registry.register(cmd!("stage.mesh", "Mesh", "Workflow"));
    registry.register(cmd!("stage.results", "Results", "Workflow"));

    // === Home / Run ===
    registry.register(cmd!("solve.run", "Solve", "Solve"));
    registry.register(cmd!("solve.update", "Update", "Solve"));

    // === Model / Import ===
    registry.register(cmd!("model.import_cad", "Import CAD", "Model"));
    registry.register(cmd!("model.units", "Units", "Model"));
    registry.register(cmd!("model.coord_sys", "Coord Sys", "Model"));

    // === Model / Create ===
    registry.register(cmd!("model.box", "Box", "Model"));
    registry.register(cmd!("model.cylinder", "Cylinder", "Model"));
    registry.register(cmd!("model.sphere", "Sphere", "Model"));
    registry.register(cmd!("model.plane", "Plane", "Model"));
    registry.register(cmd!("model.sketch", "Sketch", "Model"));

    // === Model / Edit ===
    registry.register(cmd!("model.move", "Move", "Model"));
    registry.register(cmd!("model.rotate", "Rotate", "Model"));
    registry.register(cmd!("model.scale", "Scale", "Model"));
    registry.register(cmd!("model.mirror", "Mirror", "Model"));
    registry.register(cmd!("model.boolean", "Boolean", "Model"));

    // === Model / Topology ===
    registry.register(cmd!("model.split", "Split", "Model"));
    registry.register(cmd!("model.trim", "Trim", "Model"));
    registry.register(cmd!("model.merge", "Merge", "Model"));
    registry.register(cmd!("model.extract", "Extract", "Model"));

    // === Model / Named Selections ===
    registry.register(cmd!("model.named_sel", "Named Sel", "Model"));

    // === Mesh / Generate ===
    registry.register(cmd!("mesh.surface", "Surface Mesh", "Mesh"));
    registry.register(cmd!("mesh.volume", "Volume Mesh", "Mesh"));
    registry.register(cmd!("mesh.remesh", "Remesh", "Mesh"));

    // === Mesh / Sizing ===
    registry.register(cmd!("mesh.global_size", "Global Size", "Mesh"));
    registry.register(cmd!("mesh.local_size", "Local Size", "Mesh"));
    registry.register(cmd!("mesh.growth_rate", "Growth Rate", "Mesh"));

    // === Mesh / Quality ===
    registry.register(cmd!("mesh.quality_map", "Quality Map", "Mesh"));
    registry.register(cmd!("mesh.quality_report", "Report", "Mesh"));

    // === Mesh / Mesh Edit ===
    registry.register(cmd!("mesh.smooth", "Smooth", "Mesh"));
    registry.register(cmd!("mesh.swap_edge", "Swap Edge", "Mesh"));
    registry.register(cmd!("mesh.collapse", "Collapse", "Mesh"));
    registry.register(cmd!("mesh.local_remesh", "Local Remesh", "Mesh"));

    // === Inspect/Repair ===
    registry.register(cmd!("inspect.geo_check", "Geo Check", "Inspect"));
    registry.register(cmd!("inspect.mesh_check", "Mesh Check", "Inspect"));
    registry.register(cmd!("inspect.stitch", "Stitch", "Repair"));
    registry.register(cmd!("inspect.fill_holes", "Fill Holes", "Repair"));
    registry.register(cmd!("inspect.fix_normals", "Fix Normals", "Repair"));
    registry.register(cmd!("inspect.issue_nav", "Issue Nav", "Inspect"));

    // === Results / Load ===
    registry.register(cmd!("results.load", "Load Results", "Results"));
    registry.register(cmd!("results.time_step", "Time Step", "Results"));
    registry.register(cmd!("results.variables", "Variables", "Results"));

    // === Results / Visualization ===
    registry.register(cmd!("results.contour", "Contour", "Results"));
    registry.register(cmd!("results.vector", "Vector", "Results"));
    registry.register(cmd!("results.streamline", "Streamline", "Results"));
    registry.register(cmd!("results.isosurface", "Isosurface", "Results"));

    // === Results / Section ===
    registry.register(cmd!("results.slice", "Slice Plane", "Results"));
    registry.register(cmd!("results.clip_box", "Clip Box", "Results"));
    registry.register(cmd!("results.cut_line", "Cut Line", "Results"));

    // === Results / Probe ===
    registry.register(cmd!("results.probe_point", "Point Probe", "Results"));
    registry.register(cmd!("results.probe_line", "Line Probe", "Results"));

    // === Results / Plot ===
    registry.register(cmd!("results.xy_plot", "XY Plot", "Results"));
    registry.register(cmd!("results.export_csv", "Export CSV", "Results"));

    // === View ===
    registry.register(cmd!("view.front", "Front", "View"));
    registry.register(cmd!("view.back", "Back", "View"));
    registry.register(cmd!("view.top", "Top", "View"));
    registry.register(cmd!("view.bottom", "Bottom", "View"));
    registry.register(cmd!("view.left", "Left", "View"));
    registry.register(cmd!("view.right", "Right", "View"));
    registry.register(cmd!("view.iso", "Isometric", "View"));
    registry.register(cmd!("view.ortho", "Ortho", "View"));
    registry.register(cmd!("view.persp", "Perspective", "View"));
    registry.register(cmd!("view.wireframe", "Wireframe", "View"));
    registry.register(cmd!("view.shaded", "Shaded", "View"));
    registry.register(cmd!("view.edges", "Edges", "View"));
    registry.register(cmd!("view.transparency", "Transparency", "View"));

    // === Automation ===
    registry.register(cmd!("auto.run_script", "Run Script", "Automation"));
    registry.register(cmd!("auto.console", "Console", "Automation"));
    registry.register(cmd!("auto.batch_import", "Batch Import", "Automation"));
    registry.register(cmd!("auto.batch_mesh", "Batch Mesh", "Automation"));
    registry.register(cmd!("auto.batch_export", "Batch Export", "Automation"));
    registry.register(cmd!("auto.record", "Record", "Automation"));
    registry.register(cmd!("auto.playback", "Playback", "Automation"));

    // === Screenshot ===
    registry.register(cmd!("tools.screenshot", "Screenshot", "Tools"));
    registry.register(cmd!("tools.report", "Report", "Tools"));
}
