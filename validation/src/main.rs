//! Compare native plug-in output with independently rendered C++ reference blocks.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;
#[cfg(target_os = "macos")]
use airwindows_host::AudioUnit;
use airwindows_host::{MAX_FRAMES, Vst3};
use airwindows_validation::{Profile, RATES, path_error};
use clap::Parser;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

const TOLERANCE: f64 = 1e-7; // -140 dBFS absolute peak error

/// Compare locally built plug-ins with corrected or original C++ audio.
#[derive(Debug, Parser)]
struct Compare {
    #[command(flatten)]
    profile: Profile,
    /// Compile unmodified sources from CHECKOUT and compare the character regressions.
    #[arg(long, value_name = "CHECKOUT", conflicts_with = "upstream")]
    character: Option<std::path::PathBuf>,
    /// Limit the comparison to these upstream effect names. Omit for all references.
    #[arg(value_name = "EFFECT")]
    names: Vec<String>,
}

mod character;
mod cpp;
mod fixture;

/// The 538 VST sources provide single and double references. AU-only
/// sources provide float audio. Retain the original double-to-float check
/// for these 27 effects alongside their native AU comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderMode {
    Single,
    Double,
    AudioUnit,
}

#[derive(Debug, Default)]
struct Stats {
    peak: f64,
    cases: usize,
    frames: usize,
    failed: usize,
}

struct Comparison<'a> {
    effect: &'a Metadata,
    // Registration lasts for this process. Reuse it across files, while each
    // rate starts with fresh instances and independent channel histories.
    #[cfg(target_os = "macos")]
    component: Option<AudioUnit<'a>>,
}

impl<'a> Comparison<'a> {
    fn new(effect: &'a Metadata) -> Self {
        Self {
            effect,
            #[cfg(target_os = "macos")]
            component: None,
        }
    }

    fn compare(&mut self, file: &[u8], mode: RenderMode, upstream: bool) -> io::Result<Stats> {
        let data = fixture::payload(file, self.effect.name, mode, upstream)?;
        self.compare_blocks(data, mode, &RATES)
    }

    fn compare_blocks(
        &mut self,
        data: &[u8],
        mode: RenderMode,
        rates: &[u32],
    ) -> io::Result<Stats> {
        let cases = fixture::parse(self.effect, data, rates)?;
        // The standard reference starts with constructor defaults. The
        // character suite checks every preset against its own stimulus.
        for (p, value) in self.effect.params.iter().zip(&cases[0].blocks[0].params) {
            if p.default != *value {
                return Err(io::Error::other(format!(
                    "default for {} is {}, expected {value}",
                    p.name, p.default
                )));
            }
        }
        self.compare_cases(cases, mode)
    }

    fn compare_cases(&mut self, cases: Vec<fixture::Case>, mode: RenderMode) -> io::Result<Stats> {
        #[cfg(target_os = "macos")]
        if mode != RenderMode::Double && self.component.is_none() {
            self.component = Some(AudioUnit::load(self.effect).map_err(io::Error::other)?);
        }
        let mut stats = Stats::default();
        for (index, case) in cases.into_iter().enumerate() {
            let result = self.run(case, mode)?;
            stats.peak = stats.peak.max(result.peak);
            stats.frames += result.frames;
            stats.cases += 1;
            if let Some(first) = result.first {
                eprintln!(
                    "{} case {index} at {} Hz peak error {:.4e}, first difference {first}",
                    self.effect.name, result.rate, result.peak
                );
                stats.failed += 1;
            }
        }
        Ok(stats)
    }

    fn run(&self, case: fixture::Case, mode: RenderMode) -> io::Result<Measurement> {
        let rate = f64::from(case.rate);
        let mut plugin = Vst3::with_capacity(self.effect, MAX_FRAMES)?;
        #[cfg(target_os = "macos")]
        let mut au = match mode {
            RenderMode::Double => None,
            RenderMode::Single | RenderMode::AudioUnit => Some(
                self.component
                    .as_ref()
                    .expect("registered AU")
                    .start(rate)
                    .map_err(io::Error::other)?,
            ),
        };
        let mut result = Measurement {
            rate: case.rate,
            ..Measurement::default()
        };
        for block in case.blocks {
            let [mut left, mut right] = block.input;
            let frames = left.len();
            #[cfg(target_os = "macos")]
            if let Some(stream) = &mut au {
                let (mut l, mut r) = (left.clone(), right.clone());
                stream
                    .process(&block.params, &mut l, &mut r)
                    .map_err(io::Error::other)?;
                result.observe("AU", &[l, r], &block.expected);
            }
            match mode {
                RenderMode::Single => {
                    plugin.process_f32(rate, &block.params, &mut left, &mut right);
                }
                RenderMode::Double | RenderMode::AudioUnit => {
                    plugin.process(rate, &block.params, &mut left, &mut right);
                    if mode == RenderMode::AudioUnit {
                        for x in left.iter_mut().chain(&mut right) {
                            *x = f64::from(*x as f32);
                        }
                    }
                }
            }
            result.observe("VST3", &[left, right], &block.expected);
            result.frames += frames;
        }
        #[cfg(target_os = "macos")]
        if let Some(au) = au {
            au.close().map_err(io::Error::other)?;
        }
        Ok(result)
    }
}

#[derive(Default)]
struct Measurement {
    rate: u32,
    peak: f64,
    frames: usize,
    first: Option<String>,
}

impl Measurement {
    fn observe(&mut self, format: &str, output: &[Vec<f64>; 2], expected: &[Vec<f64>; 2]) {
        for (ch, channel) in ["L", "R"].into_iter().enumerate() {
            for (index, (&sample, &reference)) in output[ch].iter().zip(&expected[ch]).enumerate() {
                let error = if !sample.is_finite() || !reference.is_finite() {
                    f64::INFINITY
                } else {
                    (sample - reference).abs()
                };
                self.peak = self.peak.max(error);
                if error > TOLERANCE && self.first.is_none() {
                    let frame = self.frames + index;
                    self.first = Some(format!(
                        "{format} {channel}[{frame}] expected {reference:.8e} got {sample:.8e}"
                    ));
                }
            }
        }
    }
}

// This audited source list is independent of the generated manifests.
// Upstream source format and the Rust plug-in's channel layout differ.
const AU_ONLY: &str = include_str!("../au-only.txt");

fn manifest_names(manifest: &str) -> io::Result<BTreeSet<&str>> {
    let mut available = BTreeSet::new();
    for name in manifest.lines() {
        if name.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "empty effect name in reference manifest",
            ));
        }
        if !available.insert(name) {
            return Err(io::Error::other(format!("duplicate reference for {name}")));
        }
    }
    Ok(available)
}

fn upstream_effects(
    profile: Profile,
    manifest: &str,
    au_manifest: &str,
    names: &[String],
) -> io::Result<Vec<(&'static Metadata, RenderMode)>> {
    if manifest.is_empty() {
        return Err(io::Error::other("reference generation incomplete"));
    }
    let available = manifest_names(manifest)?;
    let units = manifest_names(au_manifest)?;
    let au_only = manifest_names(AU_ONLY)?;
    for &name in &units {
        if profile.single || !available.contains(name) || !au_only.contains(name) {
            return Err(io::Error::other(format!(
                "unexpected AU reference for {name}"
            )));
        }
    }
    let mut catalog = BTreeMap::new();
    for effect in CATALOG {
        if catalog.insert(effect.name, effect).is_some() {
            return Err(io::Error::other(format!(
                "duplicate Rust effect {}",
                effect.name
            )));
        }
        if names.is_empty()
            && effect.parent.is_none()
            && !(profile.single && au_only.contains(effect.name))
            && !available.contains(effect.name)
        {
            return Err(io::Error::other(format!(
                "missing reference for {}",
                effect.name
            )));
        }
    }
    let resolve = |name: &str| {
        let Some(&effect) = catalog.get(name) else {
            return Err(io::Error::other(format!(
                "{name} missing from Rust catalog"
            )));
        };
        if let Some(parent) = effect.parent {
            return Err(io::Error::other(format!(
                "{name} is a fork variant. Compare {parent} against upstream."
            )));
        }
        if !available.contains(name) {
            return Err(io::Error::other(format!(
                "{name} absent from {}",
                profile.dir().display()
            )));
        }
        let mode = if au_only.contains(name) {
            if !units.contains(name) {
                return Err(io::Error::other(format!("{name} requires an AU reference")));
            }
            RenderMode::AudioUnit
        } else if profile.single {
            RenderMode::Single
        } else {
            RenderMode::Double
        };
        Ok((effect, mode))
    };
    if names.is_empty() {
        manifest.lines().map(resolve).collect()
    } else {
        let mut requested = BTreeSet::new();
        for name in names {
            if !requested.insert(name) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("duplicate effect {name}"),
                ));
            }
        }
        names.iter().map(|name| resolve(name)).collect()
    }
}

fn main() -> io::Result<ExitCode> {
    let Compare {
        profile,
        character,
        names,
    } = Compare::parse();
    if let Some(root) = character {
        return character::run(&root, profile.single, &names);
    }
    let dir = profile.dir();
    if !dir.try_exists().map_err(path_error(dir))? {
        return Err(io::Error::other(format!(
            "{} missing. Run make-reference with the same flags first.",
            dir.display()
        )));
    }
    let lock = profile.lock_file()?;
    lock.lock_shared()?;
    let read_manifest = |file: &str| {
        let path = dir.join(file);
        fs::read_to_string(&path).map_err(path_error(&path))
    };
    let effects = upstream_effects(
        profile,
        &read_manifest("effects.txt")?,
        &read_manifest("float-effects.txt")?,
        &names,
    )?;
    check(&effects, |effect, mode| {
        let path = dir.join(format!("{}.bin", effect.name));
        let data = fs::read(&path).map_err(path_error(&path))?;
        Comparison::new(effect).compare(&data, mode, profile.upstream)
    })
}

fn check(
    effects: &[(&Metadata, RenderMode)],
    compare: impl Fn(&Metadata, RenderMode) -> io::Result<Stats> + std::panic::RefUnwindSafe,
) -> io::Result<ExitCode> {
    let mut failed = 0;
    let mut exact = 0;
    let mut total = Stats::default();
    for &(effect, mode) in effects {
        let name = effect.name;
        // Isolate each processor so one panic still leaves a full failure report.
        match std::panic::catch_unwind(|| compare(effect, mode)) {
            Ok(Ok(stats)) => {
                total.cases += stats.cases;
                total.frames += stats.frames;
                total.failed += stats.failed;
                if stats.failed > 0 {
                    failed += 1;
                } else {
                    total.peak = total.peak.max(stats.peak);
                    exact += usize::from(stats.peak == 0.0);
                }
            }
            Ok(Err(err)) => {
                eprintln!("{name} could not compare, {err}");
                failed += 1;
            }
            Err(_) => {
                eprintln!("{name} panicked");
                failed += 1;
            }
        }
    }
    let passed = effects.len() - failed;
    writeln!(
        io::stdout().lock(),
        "{passed}/{} effects within {TOLERANCE:e}, {exact} exact. Peak error among passes {:.4e}. {} of {} rendered cases differed, {} stereo frames compared.",
        effects.len(),
        total.peak,
        total.failed,
        total.cases,
        total.frames
    )?;
    Ok(if failed == 0 && passed > 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::{
        AU_ONLY, CATALOG, Compare, Comparison, Metadata, Profile, RenderMode, upstream_effects,
    };
    use clap::{Parser, error::ErrorKind};
    use std::io;
    use std::path::Path;

    #[test]
    fn flags_preserve_positional_order_and_select_distinct_profiles() {
        for (flags, dir) in [
            (vec![], "target/reference"),
            (vec!["--upstream"], "target/reference-upstream"),
            (vec!["--f32"], "target/reference32"),
            (vec!["--upstream", "--f32"], "target/reference32-upstream"),
        ] {
            let args = ["airwindows-validation", "Slew4"]
                .into_iter()
                .chain(flags)
                .chain(["Mackity"]);
            let Compare { profile, names, .. } = Compare::try_parse_from(args).unwrap();
            assert_eq!(profile.dir(), Path::new(dir));
            assert_eq!(names, ["Slew4", "Mackity"]);
        }
    }

    #[test]
    fn character_builds_from_a_checkout_and_accepts_a_subset() {
        let cmd = ["airwindows-validation", "--character", "../upstream"];
        let args = Compare::try_parse_from(cmd.into_iter().chain(["--f32", "MV", "MV2"])).unwrap();
        assert_eq!(args.character.as_deref(), Some(Path::new("../upstream")));
        assert!(args.profile.single);
        assert_eq!(args.names, ["MV", "MV2"]);
        let err = Compare::try_parse_from(cmd.into_iter().chain(["--upstream"])).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::ArgumentConflict);
        assert!(Compare::try_parse_from(&cmd[..2]).is_err());
    }

    #[test]
    fn comparison_distinguishes_help_and_unknown_flags_from_effects() {
        for (flag, kind) in [
            ("--help", ErrorKind::DisplayHelp),
            ("--f23", ErrorKind::UnknownArgument),
        ] {
            let err = Compare::try_parse_from(["airwindows-validation", flag]).unwrap_err();
            assert_eq!(err.kind(), kind);
        }
    }

    #[test]
    fn full_comparison_requires_each_upstream_port_exactly_once() {
        let profile = Profile::default();
        let mut original: Vec<_> = CATALOG
            .iter()
            .filter(|d| d.parent.is_none())
            .map(|d| d.name)
            .collect();
        let effects = upstream_effects(profile, &original.join("\n"), AU_ONLY, &[])
            .expect("all upstream ports have references");
        assert_eq!(effects.len(), original.len());
        assert!(effects.iter().all(|(d, _)| d.parent.is_none()));

        // Plus effects have no upstream references in this catalog.
        original.push("Madoggy");
        assert!(upstream_effects(profile, &original.join("\n"), AU_ONLY, &[]).is_err());
        original.pop();
        let first = original[0];
        for replacement in [first, "Madoggy", "Unknown"] {
            original[1] = replacement;
            assert!(upstream_effects(profile, &original.join("\n"), AU_ONLY, &[]).is_err());
        }
    }

    #[test]
    fn single_precision_requires_only_and_all_vst_sources() {
        let profile = Profile {
            single: true,
            upstream: false,
        };
        let mut vst: Vec<_> = CATALOG
            .iter()
            .filter(|d| d.parent.is_none() && !AU_ONLY.lines().any(|name| name == d.name))
            .map(|d| d.name)
            .collect();
        let effects = upstream_effects(profile, &vst.join("\n"), "", &[]).unwrap();
        assert_eq!(effects.len(), 538);
        assert!(effects.iter().all(|(_, mode)| *mode == RenderMode::Single));
        vst.push("SampleUndelay");
        assert!(upstream_effects(profile, &vst.join("\n"), "", &[]).is_err());
        vst.pop();
        vst.pop();
        assert!(upstream_effects(profile, &vst.join("\n"), "", &[]).is_err());
    }

    #[test]
    fn stereo_au_sources_must_run_the_au_comparison() {
        let profile = Profile::default();
        let manifest = "SampleUndelay\nMackity";
        let names = ["SampleUndelay".to_owned()];
        let effects = upstream_effects(profile, manifest, "SampleUndelay", &names).unwrap();
        assert_eq!(effects[0].1, RenderMode::AudioUnit);
        assert!(!effects[0].0.mono);
        for units in [
            "",
            "Mackity",
            "SampleUndelay\nSampleUndelay",
            "SampleUndelay\nGatelinked",
        ] {
            assert!(upstream_effects(profile, manifest, units, &names).is_err());
        }
    }

    #[test]
    fn focused_comparisons_check_the_requested_upstream_processors() {
        for single in [false, true] {
            let profile = Profile {
                single,
                upstream: true,
            };
            let names = ["Mackity".to_owned()];
            assert!(upstream_effects(profile, "Mackity", "", &names).is_ok());
            let duplicate = ["Mackity".to_owned(), "Mackity".to_owned()];
            assert!(upstream_effects(profile, "Mackity", "", &duplicate).is_err());
            assert!(upstream_effects(profile, "Mackity\n\nSlew4", "", &names).is_err());
            assert!(upstream_effects(profile, "Slew4", "", &names).is_err());
            assert!(upstream_effects(profile, "Madoggy", "", &["Madoggy".to_owned()]).is_err());
            assert!(upstream_effects(profile, "Mackity", "", &[]).is_err());
        }
    }

    #[test]
    fn rejects_incompatible_references_before_loading_a_host() {
        let mut comparison = Comparison::new(mono());
        for header in [
            "",
            "AWREF1 vst32 corrected LeftoMon",
            "AWREF1 vst32 corrected LeftoMono",
            "AWREF1 vst32 corrected RightoMono\n",
            "AWREF1 vst64 corrected LeftoMono\n",
            "AWREF1 au corrected LeftoMono\n",
            "AWREF1 vst32 upstream LeftoMono\n",
            "AWREF2 vst32 corrected LeftoMono\n",
        ] {
            let bytes = [header.as_bytes(), &fixture(0.25)].concat();
            let error = comparison
                .compare(&bytes, RenderMode::Single, false)
                .expect_err("incompatible reference");
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
            assert!(error.to_string().contains("reference header"));
            assert!(error.to_string().contains("make-reference"));
            #[cfg(target_os = "macos")]
            assert!(comparison.component.is_none());
        }
    }

    #[test]
    fn strips_only_the_header_written_by_each_reference_host() {
        use RenderMode::{AudioUnit, Double, Single};
        let body = fixture(0.25);
        for (mode, upstream, header) in [
            (Double, false, "AWREF1 vst64 corrected LeftoMono\n"),
            (Single, true, "AWREF1 vst32 upstream LeftoMono\n"),
            (AudioUnit, false, "AWREF1 au corrected LeftoMono\n"),
        ] {
            let bytes = [header.as_bytes(), &body].concat();
            let payload = super::fixture::payload(&bytes, mono().name, mode, upstream).unwrap();
            assert_eq!(payload, body);
        }
    }

    fn check_block(effect: &Metadata, data: &[u8], mode: RenderMode) -> io::Result<super::Stats> {
        Comparison::new(effect).compare_blocks(data, mode, &[44_100])
    }

    #[test]
    fn outdated_or_repeated_rates_cannot_count_as_full_coverage() {
        let data = fixture(0.25);
        let err = Comparison::new(mono())
            .compare_blocks(&data, RenderMode::Double, &super::RATES)
            .expect_err("a previous reference file needs regeneration");
        assert!(err.to_string().contains("make-reference"));
        let mut repeated = data.clone();
        repeated[..4].copy_from_slice(&2u32.to_le_bytes());
        repeated.extend_from_slice(&data[8..]);
        let err = Comparison::new(mono())
            .compare_blocks(&repeated, RenderMode::Double, &[44_100, 132_300])
            .expect_err("the second case must exercise the three-frame clock");
        assert!(err.to_string().contains("132300"));
    }

    // One one-frame block in the host's binary format.
    fn fixture(right_output: f64) -> Vec<u8> {
        let mut bytes = Vec::new();
        for n in [1_u32, 0, 44_100, 1, 1] {
            bytes.extend(n.to_le_bytes());
        }
        for sample in [0.25, -0.5, 0.25, right_output] {
            bytes.extend(sample.to_le_bytes());
        }
        bytes
    }

    fn mono() -> &'static Metadata {
        CATALOG
            .iter()
            .find(|d| d.name == "LeftoMono")
            .expect("the test fixture requires LeftoMono")
    }

    #[test]
    fn unsupported_sample_rate_cannot_turn_a_bypass_into_a_pass() {
        // LeftoMono must replace the right channel, but at zero Hz the
        // processor rejects the block and leaves both samples untouched.
        let mut data = fixture(-0.5);
        data[8..12].copy_from_slice(&0_u32.to_le_bytes());
        let error = check_block(mono(), &data, RenderMode::Double)
            .expect_err("unrendered samples must not count toward validation");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn malformed_automation_cannot_silently_skip_a_block() {
        let effect = CATALOG
            .iter()
            .find(|d| d.name == "PurestGain")
            .expect("gain fixture");
        let mut data = Vec::new();
        for n in [1_u32, 2, 44_100, 2] {
            data.extend(n.to_le_bytes());
        }
        for gain in [0.5_f32, f32::NAN] {
            data.extend(1_u32.to_le_bytes());
            data.extend(gain.to_le_bytes());
            data.extend(1_f32.to_le_bytes());
            for sample in [0.25_f64, -0.5, 0.25, -0.5] {
                data.extend(sample.to_le_bytes());
            }
        }
        let error = check_block(effect, &data, RenderMode::Double)
            .expect_err("nonfinite automation must not pass as a dry signal");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn requires_audio_in_every_case_and_a_supported_host_block_size() {
        let mut data = fixture(0.25);
        data[12..16].copy_from_slice(&0_u32.to_le_bytes());
        data.truncate(16);
        let error = check_block(mono(), &data, RenderMode::Double)
            .expect_err("an empty case cannot validate a rate");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        let mut data = fixture(0.25);
        let count = super::MAX_FRAMES + 1;
        data[16..20].copy_from_slice(&(count as u32).to_le_bytes());
        data.resize(20 + count * size_of::<[f64; 4]>(), 0);
        let error = check_block(mono(), &data, RenderMode::Double)
            .expect_err("reject an unsupported block before calling the processor");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn rejects_invalid_reference_audio_and_empty_blocks() {
        let invalid_audio = |sample: f64| {
            let mut data = fixture(0.25);
            data[20..28].copy_from_slice(&sample.to_le_bytes());
            data
        };
        let mut empty = fixture(0.25);
        empty[12..16].copy_from_slice(&2_u32.to_le_bytes());
        empty.extend(0_u32.to_le_bytes());
        for data in [invalid_audio(f64::NAN), invalid_audio(f64::MAX), empty] {
            let error = check_block(mono(), &data, RenderMode::Single)
                .expect_err("every host block must contain valid inputs");
            assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        }
    }

    #[test]
    fn compares_both_channels_at_both_precisions() {
        let mut comparison = Comparison::new(mono());
        for mode in [
            RenderMode::Single,
            RenderMode::Double,
            RenderMode::AudioUnit,
        ] {
            let passing = comparison
                .compare_blocks(&fixture(0.25), mode, &[44_100])
                .expect("the fixture contains a complete stereo block");
            assert_eq!((passing.frames, passing.failed, passing.peak), (1, 0, 0.0));
            for bad_sample in [-0.5, f64::INFINITY, f64::NAN] {
                let failing = comparison
                    .compare_blocks(&fixture(bad_sample), mode, &[44_100])
                    .expect(
                        "an incorrect sample should count as a difference, not a malformed block",
                    );
                assert_eq!(failing.failed, 1);
            }
        }
    }

    #[test]
    fn requires_a_complete_fixture_with_the_expected_parameter_count() {
        let mut data = fixture(0.25);
        assert!(check_block(mono(), &data[..data.len() - 1], RenderMode::Double).is_err());
        let with_params = CATALOG
            .iter()
            .find(|d| !d.params.is_empty())
            .expect("the catalog contains a parameterized effect");
        assert!(check_block(with_params, &data, RenderMode::Double).is_err());
        let mut truncated = data.clone();
        truncated[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        let error = check_block(mono(), &truncated, RenderMode::Double)
            .expect_err("an impossible frame count must fail before allocating");
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
        data.push(0);
        assert!(check_block(mono(), &data, RenderMode::Double).is_err());
    }
}
