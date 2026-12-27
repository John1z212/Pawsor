fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=app.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("icons/icon.ico", "1");
        res.set_manifest_file("app.manifest");
        res.compile().expect("Failed to embed Windows icon and DPI manifest into Pawsor.exe");
    }
}
