fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .set("ProductName", "Look at the Hand")
            .set("FileDescription", "Look at the Hand")
            .set("OriginalFilename", "look-at-the-hand.exe")
            .compile()
            .expect("Windows application icon");
    }
    println!("cargo:rerun-if-changed=translations");
    let config = slint_build::CompilerConfiguration::new()
        .with_default_translation_context(slint_build::DefaultTranslationContext::None)
        .with_bundled_translations(std::path::PathBuf::from("translations"))
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/panel.slint", config)
        .expect("Cannot build the settings panel");
}
