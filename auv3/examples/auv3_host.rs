//! Resolve the principal class, instantiate each distinct component through
//! AUAudioUnitFactory and exercise AudioToolbox's public render block.
#[cfg(target_os = "macos")]
#[path = "host/check.rs"]
mod host;

#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    host::check()
}

#[cfg(not(target_os = "macos"))]
fn main() {}
