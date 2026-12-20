//! Discrete audio routing and independently running modes must not
//! splice their outputs when a host sends a new menu index.
use super::{find, load_small};
use airwindows_host::Vst3;

const RATES: [usize; 6] = [44100, 48000, 88200, 96000, 176400, 192000];

#[test]
fn routing_switches_retrace_the_audible_gain() {
    for (name, changed) in [("Flipity", [-0.125, -0.375]), ("MoNoam", [-0.125, 0.])] {
        let mut fx = load_small(find(name));
        for rate in RATES {
            let hz = rate as f64;
            for render in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut send = |mode, frames: usize, start: f64| {
                    let mut l = vec![0.375; frames];
                    let mut r = vec![0.125; frames];
                    render(&mut fx, hz, &[mode], &mut l, &mut r);
                    for (i, (x, y)) in l.iter().zip(r).enumerate() {
                        let sign = if mode == 0. { -1. } else { 1. };
                        let weight = (start + sign * (i + 1) as f64 * 500. / hz).clamp(0., 1.);
                        for (before, after, sample) in
                            [(0.375, changed[0], *x), (0.125, changed[1], y)]
                        {
                            let expected = before * (1. - weight) + after * weight;
                            assert!(
                                (sample - expected).abs() < 1e-6,
                                "{name} at {rate} Hz, frame {i}: {sample} vs {expected}"
                            );
                        }
                    }
                };
                let half = rate / 1000;
                send(0., 1, 0.);
                send(1., half, 0.);
                send(0., half + 1, half as f64 * 500. / hz);
                send(1., 2 * half + 4, 0.);
                send(0., 2 * half + 4, 1.);
                assert_eq!(fx.latency(), 0);
            }
        }
    }
}

#[test]
fn starship_edits_keep_the_first_draw_of_the_old_walk() {
    let d = find("VoiceOfTheStarship");
    let mut fx = load_small(d);
    for rate in RATES {
        let hz = rate as f64;
        let lag = airwindows_dsp::resample::full_window_latency(hz) as usize / 2;
        for render in [Vst3::process, Vst3::process_f32] {
            let mut measure = |change: bool| {
                fx.reset();
                let mut l = vec![0.; rate / 10];
                let mut r = l.clone();
                for (a, b) in l.chunks_mut(127).zip(r.chunks_mut(127)) {
                    render(&mut fx, hz, &[0.5, 0.62], a, b);
                }
                let mode = if change { 0. } else { 0.62 };
                let mut l = vec![0.; lag + rate / 300];
                let mut r = l.clone();
                render(&mut fx, hz, &[0.5, mode], &mut l, &mut r);
                [l[lag], r[lag], *l.last().unwrap()]
            };
            let old = measure(false);
            let new = measure(true);
            assert!(old[0].abs().max(old[1].abs()) > 0.001);
            // The old algorithm still contributes all but the first
            // 1/88.2 of the fade at the aligned edit instant. With
            // Filter=0.5 a fresh walk can contribute at most a unit
            // draw through the first filter and the 5.5-sample mean.
            let cutoff = 0.545_f64.powi(3);
            let bound = cutoff * (1. - cutoff) * 0.1 / 5.5;
            for ch in 0..2 {
                assert!(
                    (new[ch] - old[ch]).abs() < (old[ch].abs() + bound) / 88.2 + 1e-7,
                    "{rate} Hz: old {old:?} vs new {new:?}"
                );
            }
            assert!((new[2] - old[2]).abs() > 1e-5);
            assert_eq!(fx.latency(), 0);
        }
    }
}
