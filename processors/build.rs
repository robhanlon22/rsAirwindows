//! Link the selected kernels in catalog order without building native adapters.
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

fn main() -> io::Result<()> {
    // plugin! also declares the three native entry points in standalone crates.
    println!("cargo::rustc-check-cfg=cfg(feature, values(\"au\", \"clap\", \"vst3\"))");
    println!("cargo::rerun-if-changed=build.rs");
    let plugins = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../plugins");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build directory"));
    let mut modules = fs::File::create(output.join("processors.rs"))?;
    let mut selected = Vec::new();
    for entry in airwindows_catalog::entries() {
        let name = entry.module;
        let feature = format!("CARGO_FEATURE_{}", name.to_ascii_uppercase());
        if cfg!(feature = "all") || env::var_os(feature).is_some() {
            let path = plugins.join(name).join("src/lib.rs");
            writeln!(modules, "#[path = {path:?}] mod {name};")?;
            selected.push(name);
        }
    }
    writeln!(modules, "static ENTRIES: &[Entry] = &[")?;
    for name in selected {
        writeln!(modules, "    {name}::DIRECT,")?;
    }
    writeln!(modules, "];")
}
