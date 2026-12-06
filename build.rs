fn main() {
    println!("cargo:rerun-if-changed=assets/capslang.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winres::WindowsResource::new()
            .set_icon("assets/capslang.ico")
            .compile()
            .expect("failed to embed assets/capslang.ico as icon resource 1");
    }
}
