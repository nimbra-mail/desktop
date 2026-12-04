//! On Windows, gives nimbra.exe its icon and version details (what Explorer, the taskbar
//! and Settings > Apps show). Nothing to do for other systems.

fn main() {
    println!("cargo:rerun-if-changed=assets/windows/nimbra.ico");
    // Building for Windows on Windows only: the resource compiler is the Windows SDK's. A
    // check from a Mac (`cargo xwin clippy`) needs no icon.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || !cfg!(windows) {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/windows/nimbra.ico")
        .set("ProductName", "Nimbra")
        .set("FileDescription", "Nimbra")
        .set("InternalName", "nimbra")
        .set("OriginalFilename", "nimbra.exe");
    if let Err(error) = resource.compile() {
        // A build without the SDK's tools still makes a working exe, with the default icon.
        println!("cargo:warning=no icon in nimbra.exe: {error}");
    }
}
