//! Compile the test host in isolation and start a fresh process per stimulus.
use airwindows_validation::path_error;
use std::io;
use std::path::Path;
use std::process::Command;

pub(super) fn audio_unit(name: &str, mono: bool, wide: bool) -> String {
    let ty = format!("ref_{name}::{name}");
    if mono {
        let sample = if wide { "double" } else { "float" };
        format!("DualMono<{ty}, {ty}::{name}Kernel, {sample}>")
    } else {
        format!("Stereo<{ty}>")
    }
}

pub(super) fn render(
    src: &Path,
    target: &Path,
    cpp: &str,
    executable: &str,
    cases: usize,
) -> io::Result<()> {
    let compiled = Command::new("clang++")
        .current_dir(target)
        .args([
            "-std=c++20",
            "-fno-access-control",
            "-fwrapv",
            "-fno-strict-float-cast-overflow",
            "-ffp-contract=off",
            "-Wno-multichar",
            "-Wno-deprecated-enum-float-conversion",
            "-Wno-unused-value",
            "-iquote",
            ".",
            "-I",
        ])
        .arg(src)
        .args([cpp, "-o", executable])
        .status()
        .map_err(|err| io::Error::new(err.kind(), format!("running clang++ for {cpp}: {err}")))?;
    if !compiled.success() {
        return Err(io::Error::other(format!(
            "compiling {cpp} failed ({compiled})"
        )));
    }
    // Some upstream kernels (e.g. DubSub) have function-local static RNG state.
    // Start a clean process for each case to reproduce a fresh plug-in instance.
    for case in 0..cases {
        let output = Command::new(target.join(executable))
            .arg(case.to_string())
            .current_dir(target)
            .output()
            .map_err(path_error(&target.join(executable)))?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "{executable} failed in case {case} ({})\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )));
        }
    }
    Ok(())
}
