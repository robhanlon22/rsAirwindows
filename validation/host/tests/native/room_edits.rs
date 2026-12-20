//! Compare edits with the same input and elapsed time at held settings.
use super::{Vst3, find, load_small};
use std::f64::consts::TAU;

fn change(
    name: &str,
    rate: f64,
    single: bool,
    slot: usize,
    from: f32,
    to: f32,
    tone: bool,
) -> [Vec<f64>; 2] {
    let desc = find(name);
    let mut controls: Vec<_> = desc
        .params
        .iter()
        .map(|p| {
            if p.name.ends_with("Wet") {
                1.
            } else {
                p.default
            }
        })
        .collect();
    let mut fx = load_small(desc);
    let render = if single {
        Vst3::process_f32
    } else {
        Vst3::process
    };
    // Long rooms must already be returning the signal at the edit.
    let warm = if name.starts_with('k') {
        (16_384. * rate / 44100.).ceil() as usize
    } else {
        16_384
    };
    let at = warm + desc.latency_at(rate) as usize;
    let [mut left, mut right] = [(67., 0.25), (53., -0.25)].map(|(hz, level): (f64, f64)| {
        (0..at + 1024)
            .map(|j| {
                if tone {
                    level * (TAU * hz * j as f64 / rate).sin()
                } else {
                    level
                }
            })
            .collect::<Vec<_>>()
    });
    for (range, value, block) in [(0..warm, from, 256), (warm..at + 1024, to, 17)] {
        controls[slot] = value;
        for (l, r) in left[range.clone()]
            .chunks_mut(block)
            .zip(right[range].chunks_mut(block))
        {
            render(&mut fx, rate, &controls, l, r);
        }
    }
    [left.split_off(at - 1), right.split_off(at - 1)]
}

fn step(x: &[f64]) -> f64 {
    x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0., f64::max)
}

#[test]
fn early_returns_move_before_the_next_network_tick() {
    for name in [
        "kCosmos",
        "kStation",
        "kAlienSpaceship",
        "kBeyond",
        "kWoodRoom",
        "kGuitarHall2",
        "kCathedral4",
        "kCathedral5",
    ] {
        for (rate, single) in [(44100., false), (48000., true), (96000., false)] {
            let baseline = change(name, rate, single, 3, 0., 0., false);
            let edited = change(name, rate, single, 3, 0., 1., false);
            let mut peak = 0_f64;
            for (a, b) in baseline.iter().zip(edited) {
                let difference: Vec<_> = a.iter().zip(b).map(|(x, y)| y - x).collect();
                let onset = step(&difference[..(rate * 0.00025) as usize]);
                assert!(onset < 0.012, "{name} at {rate} Hz, early step {onset}");
                peak = difference.into_iter().map(f64::abs).fold(peak, f64::max);
            }
            assert!(peak > 0.01, "{name} failed to open at {rate} Hz");
        }
    }
}

#[test]
fn a_smaller_grain_does_not_amplify_the_previous_sum() {
    for name in ["StarChild", "StarChild2"] {
        for (rate, single) in [(44100., false), (48000., true), (96000., false)] {
            let previous = change(name, rate, single, 1, 1., 1., true);
            let smaller = change(name, rate, single, 1, 1., 0., true);
            for (a, b) in previous.iter().zip(smaller) {
                assert!((a[1] - b[1]).abs() < 0.008, "{name} at {rate} Hz");
                assert!(
                    a[256..]
                        .iter()
                        .zip(&b[256..])
                        .any(|(x, y)| (x - y).abs() > 0.01)
                );
            }
        }
    }
}

#[test]
fn a_filled_predelay_keeps_playing_at_both_ends_of_the_control() {
    for name in ["Ultralight", "Ultralight2", "Ultralight3"] {
        let mut fx = load_small(find(name));
        let id = if name == "Ultralight" { 4 } else { 3 };
        for render in [Vst3::process, Vst3::process_f32] {
            for tone in [false, true] {
                fx.reset();
                let mut p = vec![0.; find(name).params.len()];
                p[id + 1] = 1.;
                if id == 4 {
                    p[2] = 1.;
                    p[3] = 1.;
                }
                // At zero damping, versions 2 and 3 expose the
                // predelay and its three allpasses directly.
                let mut last = None;
                for block in 0..60 {
                    let mut l: [f64; 1000] = std::array::from_fn(|i| {
                        if tone {
                            0.125 * (TAU * 71. * (1000 * block + i) as f64 / 48000.).sin()
                        } else {
                            0.125
                        }
                    });
                    p[id] = if (36..48).contains(&block) { 1. } else { 0. };
                    let mut r = l;
                    render(&mut fx, 48000., &p, &mut l, &mut r);
                    if block >= 36 {
                        let bound = if tone { 0.009 } else { 0.0001 };
                        assert!(
                            step(&l).max(step(&[last.unwrap(), l[0]])) < bound,
                            "{name} block {block}, tone {tone}, step {}",
                            step(&l)
                        );
                        if !tone && id == 3 {
                            assert!(l.iter().all(|x| (x - 0.125).abs() < 1e-5));
                        }
                    }
                    last = Some(l[999]);
                }
            }
        }
    }
}

#[test]
fn wall_filters_cannot_recall_previous_audio() {
    for name in ["Ultralight", "Ultralight2", "Ultralight3"] {
        let first = name == "Ultralight";
        let slot = if first { 2 } else { 1 };
        let mut fx = load_small(find(name));
        for id in slot..slot + 2 {
            fx.reset();
            let mut p = vec![0.; find(name).params.len()];
            p[0] = 1.;
            p[slot + 3] = 1.;
            for block in 0..192 {
                let enabled = !(16..176).contains(&block);
                p[id] = if enabled == first { 0. } else { 1. };
                let mut l = [if block < 16 { 0.25 } else { 0. }; 1024];
                let mut r = l;
                fx.process(48000., &p, &mut l, &mut r);
                if block >= 175 {
                    let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                    assert!(peak < 1e-5, "{name} control {id} replayed {peak}");
                }
            }
        }
    }
}

#[test]
fn the_capture_and_bass_clocks_change_without_a_gain_step() {
    for (rate, single) in [(44100., false), (48000., true)] {
        for (name, slot) in [("DeRez4", 2), ("DeRez5", 4)] {
            for lane in change(name, rate, single, slot, 0.125, 0.87, false) {
                assert!(
                    step(&lane[..4]) < 0.006,
                    "{name} first samples {:?}",
                    &lane[..4]
                );
            }
        }
        for lane in change("DeRez4", rate, single, 0, 1., 0.001, false) {
            assert!(step(&lane) < 0.006);
        }
        for lane in change("DeRez5", rate, single, 0, 0.125, 0.87, true) {
            assert!(step(&lane) < 0.02, "{rate} Hz, step {}", step(&lane));
            assert!(lane[768..].iter().any(|x| x.abs() > 0.125));
        }
    }
}

#[test]
fn changing_clock_mode_blends_the_capture_and_its_accumulator() {
    for (rate, single) in [(44100., false), (48000., true)] {
        let continuous = 0.5f32.next_up();
        for lane in change("DeBez", rate, single, 0, 0.5, continuous, false) {
            assert!(step(&lane) < 0.006, "{rate} Hz, step {}", step(&lane));
            assert!((lane[0].abs() - 0.25).abs() < 1e-3);
            assert!((lane[1024].abs() - 0.125).abs() < 1e-3);
        }
        let previous = change("kWoodRoom", rate, single, 2, 0.5, 0.5, false);
        let edited = change("kWoodRoom", rate, single, 2, 0.5, continuous, false);
        let mut peak = 0_f64;
        for (a, b) in previous.iter().zip(edited) {
            let difference: Vec<_> = a.iter().zip(b).map(|(x, y)| y - x).collect();
            let onset = step(&difference[..44]);
            assert!(onset < 0.015, "{rate} Hz, mode step {onset}");
            peak = difference[256..]
                .iter()
                .map(|x| x.abs())
                .fold(peak, f64::max);
        }
        assert!(peak > 0.03, "{rate} Hz, mode change {peak}");
    }
}
