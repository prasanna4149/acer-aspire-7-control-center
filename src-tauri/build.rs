use std::{env, fs, path::Path};

fn main() {
    // Without this, a changed icon is not picked up by the next build.
    println!("cargo:rerun-if-changed=icons");
    vendor_dll();
    tauri_build::build()
}

/// Puts the vendor DLL next to the program for runs from this folder. It may not be published, so it
/// is not in the installer, and a build without it works too (see `installer.nsh`).
fn vendor_dll() {
    const DLL: &str = "../vendor/InsydeDCHU.dll";
    println!("cargo:rerun-if-changed={DLL}");
    // target/<profile>/build/<package>/out
    let out = env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR");
    let program = Path::new(&out).ancestors().nth(3).expect("OUT_DIR is inside target");
    if Path::new(DLL).is_file()
        && let Err(e) = fs::copy(DLL, program.join("InsydeDCHU.dll"))
    {
        println!("cargo:warning=the vendor DLL was not copied: {e}");
    }
}
