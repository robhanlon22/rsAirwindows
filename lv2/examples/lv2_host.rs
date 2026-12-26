//! Load a locally built LV2 module with the target ABI, independent of the
//! process which ran Cargo or read the Turtle files via Lilv.
#[cfg(target_os = "linux")]
#[path = "host/check.rs"]
mod check;

#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
    check::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("LV2 validation requires Linux");
    std::process::exit(1);
}
