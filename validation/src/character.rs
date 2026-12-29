//! Focused comparisons with the original sources. The independent C++
//! process sees the same callbacks as the native plugin. No source editor,
//! clock wrapper, or automation mask participates in this suite.
use super::{
    AU_ONLY, Comparison, MAX_FRAMES, Metadata, Profile, RenderMode, TOLERANCE, check, cpp, fixture,
    upstream_effects,
};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

mod clocks;
mod dynamics;
mod rooms;
mod switches;

struct Block {
    settings: Option<Vec<f32>>,
    samples: Vec<[f64; 2]>,
}

struct Case {
    name: &'static str,
    rate: u32,
    blocks: Vec<Block>,
}

impl Case {
    fn new(name: &'static str, rate: u32) -> Self {
        Self {
            name,
            rate,
            blocks: Vec::new(),
        }
    }

    fn block(self, frames: u32, settings: &[f32], sample: impl FnMut(u32) -> [f64; 2]) -> Self {
        self.append(frames, Some(settings), sample)
    }

    fn defaults(self, frames: u32, sample: impl FnMut(u32) -> [f64; 2]) -> Self {
        self.append(frames, None, sample)
    }

    fn append(
        mut self,
        frames: u32,
        settings: Option<&[f32]>,
        mut sample: impl FnMut(u32) -> [f64; 2],
    ) -> Self {
        assert!(frames > 0);
        for offset in (0..frames).step_by(MAX_FRAMES) {
            let end = frames.min(offset + MAX_FRAMES as u32);
            self.blocks.push(Block {
                settings: settings.map(<[f32]>::to_vec),
                samples: (offset..end).map(&mut sample).collect(),
            });
        }
        self
    }

    // Verify the reference host used the requested block boundaries,
    // settings and input precision before comparing any output.
    fn verify(
        &self,
        reference: &fixture::Case,
        mode: RenderMode,
        defaults: &[f32],
    ) -> io::Result<()> {
        if self.blocks.len() != reference.blocks.len() {
            return Err(io::Error::other("unexpected callback count"));
        }
        for (index, (test, block)) in self.blocks.iter().zip(&reference.blocks).enumerate() {
            if test.settings.as_deref().unwrap_or(defaults) != block.params {
                return Err(io::Error::other(format!(
                    "unexpected controls at block {index}"
                )));
            }
            for (ch, audio) in block.input.iter().enumerate() {
                let input = test.samples.iter().map(|frame| match mode {
                    RenderMode::Double => frame[ch],
                    _ => f64::from(frame[ch] as f32),
                });
                if !input.eq(audio.iter().copied()) {
                    return Err(io::Error::other(format!(
                        "unexpected input at block {index}, channel {ch}"
                    )));
                }
            }
        }
        Ok(())
    }

    // Same little-endian input format as make-reference. A negative
    // control tells the C++ host to read the constructor's default.
    fn write(&self, path: &Path, count: usize, effect: &Metadata) -> io::Result<()> {
        let mut out = BufWriter::new(File::create(path)?);
        for word in [count as u32, self.rate, self.blocks.len() as u32] {
            out.write_all(&word.to_le_bytes())?;
        }
        for block in &self.blocks {
            out.write_all(&(block.samples.len() as u32).to_le_bytes())?;
            let mut settings = [-1.0_f32; 64];
            if let Some(controls) = &block.settings {
                assert_eq!(controls.len(), effect.params.len(), "{}", self.name);
                assert!(controls.iter().all(|x| (0.0..=1.0).contains(x)));
                settings[..controls.len()].copy_from_slice(controls);
            }
            for value in settings {
                out.write_all(&value.to_le_bytes())?;
            }
            for ch in 0..2 {
                for frame in &block.samples {
                    out.write_all(&frame[ch].to_le_bytes())?;
                }
            }
        }
        out.flush()
    }
}

fn stimuli(single: bool) -> BTreeMap<&'static str, Vec<Case>> {
    let mut cases = Vec::new();
    clocks::cases(&mut cases);
    dynamics::cases(&mut cases);
    switches::cases(&mut cases);
    rooms::cases(&mut cases);
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for case in cases {
        if !single || !AU_ONLY.lines().any(|name| name == case.name) {
            groups.entry(case.name).or_default().push(case);
        }
    }
    groups
}

// Some tests intentionally yield silence or passthrough at a control
// endpoint. Across the whole group, both channels must rule out a muted
// or permanently bypassed plug-in before a numerical match can count.
fn check_response(cases: &[fixture::Case]) -> io::Result<()> {
    for ch in 0..2 {
        let mut nonzero = false;
        let mut changed = false;
        for block in cases.iter().flat_map(|case| &case.blocks) {
            for (x, y) in block.input[ch].iter().zip(&block.expected[ch]) {
                nonzero |= y.abs() > TOLERANCE;
                changed |= (x - y).abs() > TOLERANCE;
            }
            if nonzero && changed {
                break;
            }
        }
        if !nonzero || !changed {
            let problem = if nonzero { "bypass" } else { "silence" };
            return Err(io::Error::other(format!(
                "channel {ch} never differs from {problem} across all stimuli"
            )));
        }
    }
    Ok(())
}

pub(super) fn run(root: &Path, single: bool, names: &[String]) -> io::Result<ExitCode> {
    if single {
        for name in names {
            if AU_ONLY.lines().any(|unit| unit == name) {
                return Err(io::Error::other(format!(
                    "{name} only has an Audio Unit source. Omit --f32 to include it."
                )));
            }
        }
    }
    let groups = stimuli(single);
    for name in names {
        if !groups.contains_key(name.as_str()) {
            return Err(io::Error::other(format!(
                "no --character comparison registered for {name}"
            )));
        }
    }
    let available: Vec<_> = groups.keys().copied().collect();
    let au: Vec<_> = AU_ONLY
        .lines()
        .filter(|name| groups.contains_key(name))
        .collect();
    let all: Vec<_> = available.iter().map(|name| (*name).to_owned()).collect();
    let effects = upstream_effects(
        Profile {
            single,
            upstream: true,
        },
        &available.join("\n"),
        &au.join("\n"),
        if names.is_empty() { &all } else { names },
    )?;
    let dir = Path::new(if single {
        "target/character32"
    } else {
        "target/character"
    });
    fs::create_dir_all(dir)?;
    let lock = File::create(dir.join("render.lock"))?;
    lock.lock()?;
    let dir = dir.canonicalize()?;
    fs::write(dir.join("reference.hpp"), include_str!("../reference.hpp"))?;
    fs::write(
        dir.join("AUEffectBase.h"),
        include_str!("../AUEffectBase.h"),
    )?;

    for unit in [false, true] {
        let mut code = Vec::new();
        writeln!(code, "#include \"reference.hpp\"")?;
        if unit {
            writeln!(code, "#include \"AUEffectBase.h\"")?;
        }
        let mut calls = Vec::new();
        let mut count = 0;
        for &(effect, mode) in &effects {
            if (mode == RenderMode::AudioUnit) != unit {
                continue;
            }
            let name = effect.name;
            let tests = &groups[name];
            count = count.max(tests.len());
            for (i, test) in tests.iter().enumerate() {
                test.write(&dir.join(format!("{name}_{i}.dat")), tests.len(), effect)?;
            }
            writeln!(
                code,
                "namespace ref_{name} {{ using reference_random::rand;"
            )?;
            // Only the supplied checkout is on the angle-include path.
            // A stale copy under target/character cannot shadow the source.
            writeln!(code, "#include <{name}/{name}.cpp>")?;
            let ty = if unit {
                let adapter = cpp::audio_unit(name, effect.mono, false);
                format!("{adapter}, ref_{name}::kNumberOfParameters")
            } else {
                writeln!(code, "#include <{name}/{name}Proc.cpp>")?;
                format!("ref_{name}::{name}, ref_{name}::kNumParameters, {single}")
            };
            writeln!(code, "}}")?;
            writeln!(
                calls,
                "if (index < {}) render<{ty}>(\"{name}\", \"{name}\", true);",
                tests.len()
            )?;
        }
        if count == 0 {
            continue;
        }
        writeln!(
            code,
            "int main(int, char** argv) {{ testCase=argv[1]; auto index=std::stoul(testCase);"
        )?;
        code.extend_from_slice(&calls);
        writeln!(code, "}}")?;
        fs::write(dir.join("original.cpp"), code)?;
        let path = if unit { "MacAU" } else { "LinuxVST/src" };
        let src = root.join("plugins").join(path).canonicalize()?;
        cpp::render(&src, &dir, "original.cpp", "original", count)?;
    }

    check(&effects, |effect, mode| {
        let tests = &groups[effect.name];
        let rates: Vec<_> = tests.iter().map(|test| test.rate).collect();
        let data = fs::read(dir.join(format!("{}.bin", effect.name)))?;
        let body = fixture::payload(&data, effect.name, mode, true)?;
        let cases = fixture::parse(effect, body, &rates)?;
        let defaults: Vec<_> = effect.params.iter().map(|p| p.default).collect();
        for (index, (test, case)) in tests.iter().zip(&cases).enumerate() {
            test.verify(case, mode, &defaults)
                .map_err(|err| io::Error::other(format!("{} case {index}: {err}", effect.name)))?;
        }
        check_response(&cases)?;
        Comparison::new(effect).compare_cases(cases, mode)
    })
}

#[test]
fn a_different_callback_or_preset_cannot_pass_on_matching_output() {
    let test = Case::new("Aura", 48_000).block(1, &[0.75, 1.], |_| [0.1, -0.1]);
    let x = f64::from(0.1_f32);
    let mut reference = fixture::Case {
        rate: 48_000,
        blocks: vec![fixture::Block {
            params: vec![0.75, 1.],
            input: [vec![x], vec![-x]],
            expected: [vec![0.], vec![0.]],
        }],
    };
    assert!(test.verify(&reference, RenderMode::Single, &[]).is_ok());
    assert!(test.verify(&reference, RenderMode::Double, &[]).is_err());
    reference.blocks[0].params[0] = 0.5;
    assert!(test.verify(&reference, RenderMode::Single, &[]).is_err());
    reference.blocks.clear();
    assert!(test.verify(&reference, RenderMode::Single, &[]).is_err());
}

#[test]
fn a_stuck_channel_cannot_hide_behind_an_intentional_mute_or_bypass() {
    let fixture = |y| fixture::Case {
        rate: 44_100,
        blocks: vec![fixture::Block {
            params: vec![],
            input: [vec![0.25], vec![-0.25]],
            expected: [vec![0.125], vec![y]],
        }],
    };
    assert!(check_response(&[fixture(0.)]).is_err());
    assert!(check_response(&[fixture(-0.25)]).is_err());
    assert!(check_response(&[fixture(0.), fixture(-0.25)]).is_ok());
}

#[test]
fn every_stimulus_exercises_a_real_port_with_valid_controls() {
    let suite = stimuli(false);
    let single = stimuli(true);
    assert_eq!((suite.len(), single.len()), (89, 86));
    for (name, tests) in suite {
        let effect = airwindows_catalog::CATALOG
            .iter()
            .find(|m| m.name == name)
            .expect(name);
        assert!(effect.parent.is_none());
        assert_eq!(
            single.contains_key(name),
            !AU_ONLY.lines().any(|n| n == name)
        );
        for test in tests {
            assert!(!test.blocks.is_empty(), "{name}");
            for block in test.blocks {
                if let Some(settings) = block.settings {
                    assert_eq!(settings.len(), effect.params.len(), "{name}");
                    assert!(settings.iter().all(|x| (0.0..=1.0).contains(x)));
                }
                assert!((1..=MAX_FRAMES).contains(&block.samples.len()));
                assert!(block.samples.iter().flatten().all(|x| x.is_finite()));
            }
        }
    }
}
