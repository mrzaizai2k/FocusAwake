fn main() {
    let cfg = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/app.slint", cfg).unwrap();
    winresource::WindowsResource::new().set_icon("assets/app.ico").compile().unwrap();
}
