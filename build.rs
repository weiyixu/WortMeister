// Embeds assets/icon.ico into the Windows executable so Explorer and the
// taskbar show the app icon. Does nothing on other platforms.
fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        if let Err(e) = res.compile() {
            // Do not fail the build when the resource compiler is missing; the
            // exe is then built without an embedded icon.
            println!("cargo:warning=could not embed Windows icon: {e}");
        }
    }
}
