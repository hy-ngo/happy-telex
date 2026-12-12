//! Puts the icons, the version information and the manifest into the .exe.

fn main() {
    println!("cargo:rerun-if-changed=resources");
    println!("cargo:rerun-if-env-changed=HT_BUILD");
    // Needs Windows' resource compiler, so only when building on Windows.
    if !cfg!(windows) {
        return;
    }
    let version = env!("CARGO_PKG_VERSION");
    let mut res = winresource::WindowsResource::new();
    res.set_icon_with_id("resources/app.ico", "1")
        .set_icon_with_id("resources/tray-dark.ico", "2")
        .set_icon_with_id("resources/tray-dark-dim.ico", "3")
        .set_icon_with_id("resources/tray-light.ico", "4")
        .set_icon_with_id("resources/tray-light-dim.ico", "5")
        .set("ProductName", "happyTelex")
        .set("FileDescription", "happyTelex")
        .set("CompanyName", "Happy Solutions")
        .set("LegalCopyright", "MIT License")
        .set("OriginalFilename", "happyTelex.exe")
        .set("InternalName", "happyTelex")
        .set("ProductVersion", version)
        .set("FileVersion", version)
        .set_manifest_file("resources/happyTelex.manifest");
    if let Err(e) = res.compile() {
        panic!("could not compile the Windows resources: {e}");
    }
}
