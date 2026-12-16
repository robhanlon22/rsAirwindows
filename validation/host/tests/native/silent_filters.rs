//! Quiet inputs distinguish filter instability from deliberate gain.
use super::{Vst3, find, load_small};

fn alternate<const N: usize>(
    name: &str,
    rate: f64,
    first: (usize, [f32; N]),
    second: (usize, [f32; N]),
) {
    let mut p = load_small(find(name));
    let mut left = [0.; 128];
    let mut right = left;
    for render in [Vst3::process, Vst3::process_f32] {
        p.reset();
        for i in 0..1500 {
            let input = if i < 750 { 0.00125 } else { 0. };
            for ((len, params), level) in [(first, input), (second, -2. * input)] {
                let l = &mut left[..len];
                let r = &mut right[..len];
                l.fill(level);
                r.fill(0.);
                render(&mut p, rate, &params, l, r);
                assert!(l.iter().all(|v| v.abs() < 0.01), "{name} cycle {i}");
                assert!(r.iter().all(|v| v.abs() < 1e-6), "{name} idle cycle {i}");
            }
        }
    }
}

#[test]
fn repeated_holt_forecasts_cannot_pump_a_silent_channel() {
    alternate(
        "Holt",
        192000.,
        (1, [0.65, 1., 0.5, 1., 1.]),
        (67, [0.12, 1., 1., 1., 1.]),
    );
    alternate("Holt2", 192000., (1, [1.; 5]), (67, [0., 1., 1., 1., 1.]));
}

#[test]
fn switching_cutoff_does_not_feed_a_silent_state_variable_filter() {
    for name in ["Dattorro", "Suzan"] {
        alternate(name, 44100., (1, [1.; 3]), (3, [0.5, 1., 1.]));
    }
}

#[test]
fn alternating_resonance_does_not_drive_donut_on_silence() {
    let settings = |q| [0.5, 0.5, 1., 0.5, q, 0.5, 1.];
    alternate("Donut", 44100., (1, settings(1.)), (1, settings(0.)));
}

#[test]
fn suzan_keeps_its_coupled_stages_aligned_at_minimum_resonance() {
    alternate("Suzan", 44100., (1, [1., 0., 1.]), (1, [0.75, 0., 1.]));
}
