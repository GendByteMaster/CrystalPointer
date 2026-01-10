fn main() {
    // Increase stack size on Windows for UI + engine.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-arg=/STACK:8388608");
    }

    // Compile Slint UI assets with the Cupertino style.
    let config = slint_build::CompilerConfiguration::new().with_style("cupertino".into());
    slint_build::compile_with_config("ui/main.slint", config)
        .expect("Failed to compile Slint UI");
}
