fn main() {
    // "fluent" sigue el tema del sistema y permite forzar claro u oscuro.
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("ui/app.slint no compila");
}
