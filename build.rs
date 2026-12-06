fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        // Task Manager shows FileDescription as the process name; it would otherwise default to the
        // long package description from Cargo.toml.
        res.set_icon("assets/icon.ico")
            .set("FileDescription", "Edit On Release Trainer")
            .set("ProductName", "Edit On Release Trainer");
        res.compile().expect("failed to embed Windows resources");
    }
}
