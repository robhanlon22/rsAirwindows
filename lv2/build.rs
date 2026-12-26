//! Give LV2 stable, static C descriptors without allocating a registry at scan time.
use std::{
    env,
    fs::File,
    io::{self, BufWriter, Write},
    path::PathBuf,
};

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return Ok(());
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build directory"));
    let mut table = BufWriter::new(File::create(out.join("descriptors.rs"))?);
    let project = env!("CARGO_PKG_REPOSITORY");
    writeln!(table, "static PLUGINS: &[plugin::Registration] = &[")?;
    for entry in airwindows_catalog::entries() {
        let name = entry.metadata.name;
        assert!(
            name.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        );
        writeln!(table, r#"plugin::Registration::new(c"{project}#{name}"),"#)?;
    }
    writeln!(table, "];\nstatic EDITORS: &[ui::Registration] = &[")?;
    for entry in airwindows_catalog::entries().filter(|e| e.has_editor()) {
        let name = entry.metadata.name;
        writeln!(table, r#"ui::Registration::new(c"{project}#{name}-ui"),"#)?;
    }
    writeln!(table, "];")?;
    table.flush()
}
