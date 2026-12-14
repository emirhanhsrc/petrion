fn main() {
    // The Objective-C shim exists only for the Mac build.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        mac_shim();
    }
    tauri_build::build()
}

fn mac_shim() {
    println!("cargo:rerun-if-changed=native/rfcomm.m");
    println!("cargo:rerun-if-changed=native/probe-info.plist");
    cc::Build::new()
        .file("native/rfcomm.m")
        .flag("-fobjc-arc")
        .compile("fbrfcomm");
    println!("cargo:rustc-link-lib=framework=IOBluetooth");
    println!("cargo:rustc-link-lib=framework=Foundation");
    println!("cargo:rustc-link-lib=framework=CoreGraphics");
    // macOS kills a binary that touches Bluetooth without a usage description.
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!(
        "cargo:rustc-link-arg-examples=-Wl,-sectcreate,__TEXT,__info_plist,{dir}/native/probe-info.plist"
    );
}
