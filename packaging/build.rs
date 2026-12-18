//! Build the effects for the same target as the native packaging tool.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!(
        "cargo:rustc-env=NATIVE_TARGET={}",
        std::env::var("TARGET").expect("Cargo target triple")
    );
}
