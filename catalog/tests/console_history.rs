//! Check inactive filter banks, silent channels and rapid retuning.
#![forbid(unsafe_code)]
use airwindows_dsp::Descriptor;

fn settings(desc: &Descriptor, edits: &[(&str, f32)]) -> Vec<f32> {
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

fn reopen(desc: &Descriptor, changes: &[(&str, f32)]) {
    let on = settings(desc, changes);
    let off = settings(desc, &[]);
    for rate in [44_100., 192_000.] {
        let mut fx = (desc.create)();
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
fn flat_eq_does_not_save_a_note_for_the_next_boost() {
    for d in [
        &rs_console_x2_pre::DESCRIPTOR,
        &rs_console_x2_channel::DESCRIPTOR,
        &rs_console_x2_buss::DESCRIPTOR,
    ] {
        reopen(d, &[("High", 1.), ("Bass", 0.)]);
    }
    for d in [
        &rs_console_h_pre::DESCRIPTOR,
        &rs_console_h_channel::DESCRIPTOR,
        &rs_console_h_buss::DESCRIPTOR,
    ] {
        reopen(d, &[("High", 1.), ("Low", 0.)]);
    }
}

#[test]
fn turning_more_back_up_releases_the_delay_and_smoothing_history() {
    for d in [
        &rs_console_x2_pre::DESCRIPTOR,
        &rs_console_h_pre::DESCRIPTOR,
        &rs_console_h_channel::DESCRIPTOR,
        &rs_console_x2_channel::DESCRIPTOR,
    ] {
        reopen(d, &[("More", 1.)]);
    }
}

#[test]
fn crossfade_cannot_replay_the_last_crushed_return() {
    for d in [
        &rs_console_h_pre::DESCRIPTOR,
        &rs_console_h_channel::DESCRIPTOR,
    ] {
        reopen(d, &[("CrossFd", 1.), ("Bass", 1.), ("Treble", 1.)]);
    }
}

const CRUSH: &[&Descriptor] = &[
    &rs_hip_crush::DESCRIPTOR,
    &rs_console_h_pre::DESCRIPTOR,
    &rs_console_h_channel::DESCRIPTOR,
];

fn crushed(d: &Descriptor, amount: f32) -> Vec<f32> {
    if d.name == "HipCrush" {
        settings(
            d,
            &[
                ("High", 1.),
                ("Mid", 1.),
                ("Low", 1.),
                ("HiCrush", amount),
                ("MdCrush", amount),
                ("LoCrush", amount),
            ],
        )
    } else {
        settings(
            d,
            &[
                ("CrossFd", 1.),
                ("Treble", 1.),
                ("HighMid", 1.),
                ("LowMid", 1.),
                ("Bass", 1.),
                ("TrCrush", amount),
                ("HMCrush", amount),
                ("LMCrush", amount),
                ("BsCrush", amount),
            ],
        )
    }
}

#[test]
fn the_input_guard_cannot_open_a_crusher_on_either_channel() {
    for d in CRUSH {
        let params = crushed(d, 1.);
        for single in [false, true] {
            let mut fx = (d.create)();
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
fn retuning_cannot_build_a_tone_from_silence() {
    for d in CRUSH {
        check_retuning(d, crushed(d, 0.5));
    }
    for d in [
        &rs_console_x2_pre::DESCRIPTOR,
        &rs_console_x2_channel::DESCRIPTOR,
        &rs_console_x2_buss::DESCRIPTOR,
        &rs_x2_buss::DESCRIPTOR,
    ] {
        let params = settings(d, &[("High", 1.), ("HMid", 0.), ("LMid", 1.), ("Bass", 0.)]);
        check_retuning(d, params);
    }
}

fn check_retuning(d: &Descriptor, mut params: Vec<f32>) {
    for frames in [1, 2, 4, 8, 16, 32, 64, 128] {
        let mut fx = (d.create)();
        for block in 0..4096 / frames {
            for (value, param) in params.iter_mut().zip(d.params) {
                if param.name.contains("Freq") || param.name.ends_with('F') {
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
