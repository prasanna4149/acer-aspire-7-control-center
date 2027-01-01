fn main() {
    // Without this, a changed icon is not picked up by the next build.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
