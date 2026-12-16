//! Cutoff automation must let go of the previous note on silence and
//! during the next note. Check the channels independently in both paths.
#![forbid(unsafe_code)]
use airwindows_catalog::CATALOG;
use airwindows_dsp::{Descriptor, Effect};
use std::f64::consts::TAU;

fn named(name: &str) -> &'static Descriptor {
    CATALOG
        .iter()
        .find(|d| d.name == name)
        .expect("catalog entry")
}

fn settings(d: &Descriptor) -> Vec<f32> {
    // Keep the control smoothing period short enough to tune both
    // endpoints before measuring the response.
    d.params
        .iter()
        .map(|p| if p.name == "Smooth" { 0.0 } else { p.default })
        .collect()
}

fn render(
    effect: &mut dyn Effect,
    single: bool,
    rate: f64,
    params: &[f32],
    mut left: [f64; 256],
) -> [[f64; 256]; 2] {
    let mut right = left.map(|x| -0.5 * x);
    if single {
        effect.process_f32(rate, params, &mut left, &mut right);
    } else {
        effect.process(rate, params, &mut left, &mut right);
    }
    [left, right]
}

fn offset_after_move(
    d: &Descriptor,
    index: usize,
    highpass: bool,
    single: bool,
    tone: bool,
) -> f64 {
    let mut p = (d.create)();
    let mut params = settings(d);
    let signal = if tone {
        std::array::from_fn(|i| 0.125 * (TAU * (i % 64) as f64 / 64.).sin())
    } else {
        [0.; 256]
    };
    let mut peak = 0.0f64;
    // Load the filter, lower the cutoff, wait for the controls to
    // settle, then measure complete cycles of the following note.
    for block in 0..104 {
        params[index] = match (highpass, block < 32) {
            (true, true) => 0.8,
            (true, false) => 0.001,
            (false, true) => 0.9,
            (false, false) => 0.01,
        };
        let input = if block < 40 { [0.5; 256] } else { signal };
        let frame = render(&mut *p, single, 192_000., &params, input);
        if block < 100 {
            continue;
        }
        for samples in frame {
            assert!(samples.iter().all(|x| x.is_finite()), "{}", d.name);
            let level = samples.iter().copied().map(f64::abs).fold(0., f64::max);
            if highpass && tone {
                assert!(level > 0.01, "{} muted the next note", d.name);
                let mean = samples.iter().sum::<f64>() / samples.len() as f64;
                peak = peak.max(mean.abs());
            } else {
                peak = peak.max(level);
            }
        }
    }
    peak
}

#[test]
fn near_closed_filters_release_the_previous_level() {
    let mut failures = vec![];
    for name in [
        "Cabs2",
        "ConsoleHChannel",
        "ConsoleHPre",
        "ConsoleX2Channel",
        "ConsoleX2Pre",
        "ConsoleR",
        "ConsoleRMono",
        "ConsoleX3",
        "ConsoleX3Mono",
        "RetroBass",
    ] {
        let d = named(name);
        for (index, control) in d.params.iter().enumerate() {
            let highpass = match control.name {
                "Hipass" | "Highpas" | "Freq" => true,
                "Lowpass" => false,
                _ => continue,
            };
            for single in [false, true] {
                for tone in [false, true] {
                    let peak = offset_after_move(d, index, highpass, single, tone);
                    if peak > 2e-4 {
                        failures.push((name, control.name, single, tone, peak));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "held levels {failures:?}");
}

#[test]
fn restoring_console_x3_depth_does_not_replay_an_old_note() {
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        let d = named(name);
        for q in ["LowpasQ", "HipassQ"] {
            let index = d.params.iter().position(|p| p.name == q).unwrap();
            for single in [false, true] {
                for rate in [44_100., 192_000.] {
                    let mut p = (d.create)();
                    let mut params = settings(d);
                    params[index - 1] = 0.8;
                    for block in 0..112 {
                        params[index] = if (32..96).contains(&block) { 0. } else { 1. };
                        let input = if block < 32 { [0.5; 256] } else { [0.; 256] };
                        let frame = render(&mut *p, single, rate, &params, input);
                        if block >= 94 {
                            for sample in frame.into_iter().flatten() {
                                assert!(
                                    sample.abs() < 2e-4,
                                    "{name} {q} {single} {rate} {block} {sample}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
