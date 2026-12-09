fn main() {
    #[cfg(feature = "ui")]
    {
        let config = slint_build::CompilerConfiguration::new();
        let config = if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            // The Windows software renderer has no runtime image decoder.
            config.embed_resources(slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer)
        } else {
            config
        };
        slint_build::compile_with_config("ui/overlay.slint", config)
            .expect("compile Slint overlay UI");
    }
}
