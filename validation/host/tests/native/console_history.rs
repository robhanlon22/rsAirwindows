//! Check inactive filter banks, silent channels and rapid retuning.
use super::{find, load};
use airwindows_dsp::Metadata;

fn settings(desc: &Metadata, edits: &[(&str, f32)]) -> Vec<f32> {
    let mut params: Vec<_> = desc.params.iter().map(|p| p.default).collect();
    for &(name, value) in edits {
        let index = desc
            .params
            .iter()
            .position(|p| p.name == name)
            .expect("strip control");
        params[index] = value;
    }
    params
}

fn reopen(desc: &Metadata, changes: &[(&str, f32)]) {
    let on = settings(desc, changes);
    let off = settings(desc, &[]);
    for rate in [44_100., 192_000.] {
        let mut fx = load(desc);
        for block in 0..284 {
            let mut left = [0.; 256];
            if block < 16 {
                for (i, x) in left.iter_mut().enumerate() {
                    *x = 0.7 * ((block * 256 + i) as f64 * 0.014).cos();
                }
            }
            let mut right = left.map(|x| -0.75 * x);
            let params = if (16..272).contains(&block) {
                &off
            } else {
                &on
            };
            fx.process(rate, params, &mut left, &mut right);
            for x in left.into_iter().chain(right) {
                assert!(x.is_finite());
                if block >= 272 {
                    assert!(
                        x.abs() < 1e-5,
                        "{} {rate} Hz, {changes:?}, block {block}, {x}",
                        desc.name
                    );
                }
            }
        }
    }
}

#[test]
fn boosting_a_flat_eq_does_not_restore_stale_audio() {
    for d in [
        find("ConsoleX2Pre"),
        find("ConsoleX2Channel"),
        find("ConsoleX2Buss"),
    ] {
        reopen(d, &[("High", 1.), ("Bass", 0.)]);
    }
    for d in [
        find("ConsoleHPre"),
        find("ConsoleHChannel"),
        find("ConsoleHBuss"),
    ] {
        reopen(d, &[("High", 1.), ("Low", 0.)]);
    }
}

#[test]
fn raising_tape_drive_again_releases_the_delay_and_smoothing_history() {
    for d in [
        find("ConsoleX2Pre"),
        find("ConsoleHPre"),
        find("ConsoleHChannel"),
        find("ConsoleX2Channel"),
    ] {
        reopen(d, &[("Tape Drive", 1.)]);
    }
}

#[test]
fn crossfade_cannot_replay_the_last_crushed_return() {
    for d in [find("ConsoleHPre"), find("ConsoleHChannel")] {
        reopen(d, &[("EQ Blend", 1.), ("Bass", 1.), ("Treble", 1.)]);
    }
}

fn crush() -> [&'static Metadata; 3] {
    [
        find("HipCrush"),
        find("ConsoleHPre"),
        find("ConsoleHChannel"),
    ]
}

fn crushed(d: &Metadata, amount: f32) -> Vec<f32> {
    if d.name == "HipCrush" {
        settings(
            d,
            &[
                ("High", 1.),
                ("Mid", 1.),
                ("Low", 1.),
                ("High Crush", amount),
                ("Mid Crush", amount),
                ("Low Crush", amount),
            ],
        )
    } else {
        settings(
            d,
            &[
                ("EQ Blend", 1.),
                ("Treble", 1.),
                ("High Mid", 1.),
                ("Low Mid", 1.),
                ("Bass", 1.),
                ("Treble Crush", amount),
                ("High Mid Crush", amount),
                ("Low Mid Crush", amount),
                ("Bass Crush", amount),
            ],
        )
    }
}

#[test]
fn the_input_guard_cannot_open_a_crusher_on_either_channel() {
    for d in crush() {
        let params = crushed(d, 1.);
        for single in [false, true] {
            let mut fx = load(d);
            for block in 0..160 {
                let mut left = [0.; 256];
                let mut right = left;
                if block < 16 {
                    for (i, v) in left.iter_mut().enumerate() {
                        *v = 1e-6 * (0.19 * i as f64).sin();
                    }
                }
                if single {
                    fx.process_f32(44_100., &params, &mut left, &mut right);
                } else {
                    fx.process(44_100., &params, &mut left, &mut right);
                }
                assert!(
                    right.iter().all(|x| x.abs() < 1e-5),
                    "{} block {block} silent right",
                    d.name
                );
                if block == 8 {
                    assert!(
                        left.iter().any(|x| x.abs() > 0.01),
                        "{} lost low-level crush",
                        d.name
                    );
                }
                if block > 150 {
                    assert!(
                        left.iter().all(|x| x.abs() < 1e-5),
                        "{} block {block} left tail",
                        d.name
                    );
                }
            }
        }
    }
}

#[test]
fn sub_ulp_residue_cannot_reopen_a_quantizer_after_a_hit() {
    use airwindows_host::Vst3;

    for d in crush().into_iter().chain([find("DeRez"), find("DeRez2")]) {
        let params = if d.name.starts_with("DeRez") {
            [1., 0., 1., 1.][..d.params.len()].to_vec()
        } else {
            crushed(d, 1.)
        };
        let mut fx = load(d);
        for rate in [44100, 48000, 88199, 88201, 96000, 192000] {
            for process in [Vst3::process, Vst3::process_f32] {
                let mut render = |floor| {
                    fx.reset();
                    let mut left = vec![floor; rate / 8];
                    let mut right = left.clone();
                    // Include a pulse that lands between converter ticks.
                    left[rate / 100 + 1] = 0.37;
                    for (a, b) in left.chunks_mut(137).zip(right.chunks_mut(137)) {
                        process(&mut fx, rate as f64, &params, a, b);
                    }
                    assert!(left.iter().any(|x| x.abs() > 0.01));
                    assert!(
                        right.iter().all(|x| x.abs() < 1e-6),
                        "{} {rate} idle channel",
                        d.name
                    );
                    left
                };
                let reference = render(0.);
                let residue = render(1e-21);
                let error = reference
                    .iter()
                    .zip(residue)
                    .map(|(a, b)| (a - b).abs())
                    .fold(0., f64::max);
                assert!(error < 1e-6, "{} {rate} tail changed by {error}", d.name);
            }
        }
    }
}

#[test]
fn retuning_cannot_build_a_tone_from_silence() {
    for d in crush() {
        check_retuning(d, crushed(d, 0.5));
    }
    for d in [
        find("ConsoleX2Pre"),
        find("ConsoleX2Channel"),
        find("ConsoleX2Buss"),
        find("X2Buss"),
    ] {
        let params = settings(
            d,
            &[
                ("High", 1.),
                ("High Mid", 0.),
                ("Low Mid", 1.),
                ("Bass", 0.),
            ],
        );
        check_retuning(d, params);
    }
}

fn check_retuning(d: &Metadata, mut params: Vec<f32>) {
    assert!(
        d.params.iter().any(|p| p.name.ends_with(" Frequency")),
        "{}",
        d.name
    );
    for frames in [1, 2, 4, 8, 16, 32, 64, 128] {
        let mut fx = load(d);
        for block in 0..4096 / frames {
            for (value, param) in params.iter_mut().zip(d.params) {
                if param.name.ends_with(" Frequency") {
                    *value = (block % 2) as f32;
                }
            }
            let mut left = [0.; 128];
            let mut right = left;
            if block == 0 {
                left[0] = 1e-8;
            }
            fx.process(44_100., &params, &mut left[..frames], &mut right[..frames]);
            for v in left.into_iter().chain(right) {
                assert!(
                    v.abs() < 1e-5,
                    "{} block {block} frames {frames}: {v}",
                    d.name
                );
            }
        }
    }
}
