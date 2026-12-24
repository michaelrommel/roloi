fn main() {
    // tauri-build does not notice changed icon files, so the Windows exe
    // resource (and with it the Explorer/taskbar icon) would stay stale.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
