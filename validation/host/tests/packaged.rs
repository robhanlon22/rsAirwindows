//! Short native load and render probes for runners that only package files.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;
use airwindows_host::{Vst3, check_clap_controls};

fn examples() -> [&'static Metadata; 4] {
    ["PurestGain", "Madoggy", "ToTape9Mono", "ConsoleX2Pre"].map(|name| {
        CATALOG
            .iter()
            .find(|effect| effect.name == name)
            .expect("packaging fixture")
    })
}

#[test]
#[ignore = "requires packaged CLAP libraries"]
fn clap() {
    for desc in examples() {
        check_clap_controls(desc).unwrap();
        #[cfg(all(feature = "editor-checks", not(target_os = "macos")))]
        if desc.name == "ConsoleX2Pre" {
            airwindows_host::check_console_view(desc, "clap").unwrap();
        }
    }
}

#[test]
#[ignore = "requires packaged VST3 modules"]
fn vst3() {
    for desc in examples() {
        let params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        let mut stream = Vst3::with_capacity(desc, 257).unwrap();
        let (mut left, mut right) = ([0.125; 257], [-0.25; 257]);
        stream.process(48_000., &params, &mut left, &mut right);
        check_output(&left, &right);
        #[cfg(all(feature = "editor-checks", not(target_os = "macos")))]
        if desc.name == "ConsoleX2Pre" {
            drop(stream);
            airwindows_host::check_console_view(desc, "vst3").unwrap();
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires packaged Audio Units"]
fn au() {
    for desc in examples() {
        let params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
        let unit = airwindows_host::AudioUnit::load(desc).unwrap();
        let mut stream = unit.start(48_000.).unwrap();
        let (mut left, mut right) = ([0.125; 257], [-0.25; 257]);
        stream.process(&params, &mut left, &mut right).unwrap();
        check_output(&left, &right);
    }
}

fn check_output(left: &[f64], right: &[f64]) {
    for channel in [left, right] {
        assert!(channel.iter().all(|x| x.is_finite()));
        assert!(channel.iter().any(|x| x.abs() > 0.001));
    }
}
