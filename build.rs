fn main() {
    // "fluent" sigue el tema del sistema y permite forzar claro u oscuro.
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("ui/app.slint no compila");

    // Icono y datos del .exe.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("recursos/tasaria.ico")
            .set("ProductName", "Tasaria")
            .set("FileDescription", "Tasaria")
            .compile()
            .expect("no se pudo incluir el icono");
    }
}
