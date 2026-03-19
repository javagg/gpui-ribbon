use gpui_ribbon::*;

pub fn build_demo_ribbon_model() -> RibbonModel {
    RibbonModel::new()
        // === Home Tab ===
        .tab(
            RibbonTab::new("home", "Home")
                .group(
                    RibbonGroup::new("file", "File")
                        .large_button("file.new")
                        .large_button("file.open")
                        .large_button("file.save")
                        .small_button("file.export"),
                )
                .group(
                    RibbonGroup::new("edit", "Edit")
                        .large_button("edit.undo")
                        .large_button("edit.redo"),
                )
                .group(
                    RibbonGroup::new("selection", "Selection")
                        .button_column(vec![
                            "select.geometry".into(),
                            "select.mesh".into(),
                            "select.probe".into(),
                        ])
                        .small_button("select.clear"),
                )
                .group(
                    RibbonGroup::new("quick_view", "Quick View")
                        .large_button("view.fit")
                        .button_column(vec![
                            "view.isolate".into(),
                            "view.hide".into(),
                            "view.show_all".into(),
                        ])
                        .large_button("view.section_toggle"),
                )
                .group(
                    RibbonGroup::new("workflow", "Workflow")
                        .large_button("stage.model")
                        .large_button("stage.mesh")
                        .large_button("stage.results"),
                )
                .group(
                    RibbonGroup::new("run", "Run")
                        .large_button("solve.run")
                        .small_button("solve.update"),
                ),
        )
        // === Model Tab ===
        .tab(
            RibbonTab::new("model", "Model")
                .group(
                    RibbonGroup::new("import", "Import & Units")
                        .large_button("model.import_cad")
                        .button_column(vec![
                            "model.units".into(),
                            "model.coord_sys".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("create", "Create")
                        .large_button("model.box")
                        .large_button("model.cylinder")
                        .large_button("model.sphere")
                        .button_column(vec![
                            "model.plane".into(),
                            "model.sketch".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("edit_model", "Edit")
                        .large_button("model.move")
                        .large_button("model.rotate")
                        .button_column(vec![
                            "model.scale".into(),
                            "model.mirror".into(),
                            "model.boolean".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("topology", "Topology")
                        .button_column(vec![
                            "model.split".into(),
                            "model.trim".into(),
                            "model.merge".into(),
                        ])
                        .large_button("model.extract"),
                )
                .group(
                    RibbonGroup::new("named_sel", "Named Selections")
                        .large_button("model.named_sel"),
                ),
        )
        // === Mesh Tab ===
        .tab(
            RibbonTab::new("mesh", "Mesh")
                .group(
                    RibbonGroup::new("generate", "Generate")
                        .large_button("mesh.surface")
                        .large_button("mesh.volume")
                        .small_button("mesh.remesh"),
                )
                .group(
                    RibbonGroup::new("sizing", "Sizing")
                        .button_column(vec![
                            "mesh.global_size".into(),
                            "mesh.local_size".into(),
                            "mesh.growth_rate".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("quality", "Quality")
                        .large_button("mesh.quality_map")
                        .small_button("mesh.quality_report"),
                )
                .group(
                    RibbonGroup::new("mesh_edit", "Mesh Edit")
                        .button_column(vec![
                            "mesh.smooth".into(),
                            "mesh.swap_edge".into(),
                            "mesh.collapse".into(),
                        ])
                        .large_button("mesh.local_remesh"),
                ),
        )
        // === Inspect/Repair Tab ===
        .tab(
            RibbonTab::new("inspect", "Inspect/Repair")
                .group(
                    RibbonGroup::new("check", "Check")
                        .large_button("inspect.geo_check")
                        .large_button("inspect.mesh_check"),
                )
                .group(
                    RibbonGroup::new("fix", "Fix")
                        .button_column(vec![
                            "inspect.stitch".into(),
                            "inspect.fill_holes".into(),
                            "inspect.fix_normals".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("diagnostics", "Diagnostics")
                        .large_button("inspect.issue_nav"),
                ),
        )
        // === Results Tab ===
        .tab(
            RibbonTab::new("results", "Results")
                .group(
                    RibbonGroup::new("load_results", "Load / Manage")
                        .large_button("results.load")
                        .button_column(vec![
                            "results.time_step".into(),
                            "results.variables".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("visualization", "Visualization")
                        .large_button("results.contour")
                        .large_button("results.vector")
                        .button_column(vec![
                            "results.streamline".into(),
                            "results.isosurface".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("section", "Section / Slice")
                        .large_button("results.slice")
                        .button_column(vec![
                            "results.clip_box".into(),
                            "results.cut_line".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("probe", "Probe")
                        .large_button("results.probe_point")
                        .small_button("results.probe_line"),
                )
                .group(
                    RibbonGroup::new("plot", "Plot")
                        .large_button("results.xy_plot")
                        .small_button("results.export_csv"),
                ),
        )
        // === View Tab ===
        .tab(
            RibbonTab::new("view_tab", "View")
                .group(
                    RibbonGroup::new("camera", "Camera")
                        .button_column(vec![
                            "view.front".into(),
                            "view.back".into(),
                            "view.top".into(),
                        ])
                        .button_column(vec![
                            "view.bottom".into(),
                            "view.left".into(),
                            "view.right".into(),
                        ])
                        .large_button("view.iso"),
                )
                .group(
                    RibbonGroup::new("display", "Display")
                        .button_column(vec![
                            "view.wireframe".into(),
                            "view.shaded".into(),
                            "view.edges".into(),
                        ])
                        .small_button("view.transparency"),
                )
                .group(
                    RibbonGroup::new("projection", "Projection")
                        .large_button("view.ortho")
                        .large_button("view.persp"),
                ),
        )
        // === Automation Tab ===
        .tab(
            RibbonTab::new("automation", "Automation")
                .group(
                    RibbonGroup::new("script", "Script")
                        .large_button("auto.run_script")
                        .large_button("auto.console"),
                )
                .group(
                    RibbonGroup::new("batch", "Batch")
                        .button_column(vec![
                            "auto.batch_import".into(),
                            "auto.batch_mesh".into(),
                            "auto.batch_export".into(),
                        ]),
                )
                .group(
                    RibbonGroup::new("record", "Record")
                        .large_button("auto.record")
                        .large_button("auto.playback"),
                ),
        )
        // === Quick Access items ===
        .quick_access("file.save")
        .quick_access("edit.undo")
        .quick_access("edit.redo")
        .quick_access("view.fit")
        .quick_access("tools.screenshot")
}
