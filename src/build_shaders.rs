pub fn build_shaders() {
    use shader_slang as slang;
    let global_session = slang::GlobalSession::new().unwrap();

    let search_path = std::ffi::CString::new("shaders/").unwrap();

    // All compiler options are available through this builder.
    let session_options = slang::CompilerOptions::default()
        .language(shader_slang::SourceLanguage::Slang)
        // .optimization(slang::OptimizationLevel::High)
        .optimization(slang::OptimizationLevel::None)
        .debug_information(slang::DebugInfoLevel::Maximal)
        .glsl_force_scalar_layout(true)
        .matrix_layout_column(true);

    let target_desc = slang::TargetDesc::default()
        .format(slang::CompileTarget::Spirv)
        .profile(global_session.find_profile("glsl_460"));

    let targets = [target_desc];
    let search_paths = [search_path.as_ptr()];

    let session_desc = slang::SessionDesc::default()
        .targets(&targets)
        .search_paths(&search_paths)
        .options(&session_options);

    let session = global_session.create_session(&session_desc).unwrap();

    fn compile_shader(file_name: &str, modules: &[(&str, &str)], session: &shader_slang::Session) {
        let module = session
            .load_module(&format!("src/track_editor/shaders/{file_name}.slang"))
            .unwrap();

        for (entry_point_name, output_file_name) in modules {
            let entry_point = module.find_entry_point_by_name(entry_point_name).unwrap();

            let program = session
                .create_composite_component_type(&[module.clone().into(), entry_point.into()])
                .unwrap();

            let linked_program = program.link().unwrap();

            let shader_bytecode = linked_program.entry_point_code(0, 0).unwrap();
            std::fs::write(
                format!("src/track_editor/shaders/{output_file_name}.spv"),
                shader_bytecode.as_slice(),
            )
            .unwrap();
        }
    }

    compile_shader(
        "gltf",
        &[("vs_main", "gltf.vert"), ("fs_main", "gltf.frag")],
        &session,
    );
    compile_shader(
        "grid",
        &[("vertexMain", "grid.vert"), ("fragmentMain", "grid.frag")],
        &session,
    );
    compile_shader(
        "sdf_shape",
        &[
            ("vertexMain", "sdf_shape.vert"),
            ("fragmentMain", "sdf_shape.frag"),
        ],
        &session,
    );
    compile_shader("fullscreen", &[("vs_main", "fullscreen.vert")], &session);
    compile_shader("compositor", &[("fs_main", "compositor.frag")], &session);
}
