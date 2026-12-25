//! Open trusted, packaged editors in their native AppKit hosts.
#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let names = std::env::args().skip(1).collect::<Vec<_>>();
    for entry in airwindows_catalog::select(&names)?.filter(|e| e.has_editor()) {
        airwindows_host::check_console_views(entry.metadata)?;
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {
    println!("This test host requires AppKit.");
}
