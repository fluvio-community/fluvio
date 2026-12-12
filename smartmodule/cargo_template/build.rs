fn main() {
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        // SmartModules import host functions (for example `copy_records`) from Fluvio.
        println!("cargo:rustc-link-arg=--allow-undefined");
    }
}
