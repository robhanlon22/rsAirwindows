//! Drive each limiter above its knee. Quiet tones alone miss changes
//! in the slew, gain and duration of the clipping envelope.
use super::{find, load_small};
use airwindows_host::Vst3;
use std::f64::consts::TAU;

const RATES: [usize; 6] = [44100, 48000, 88200, 96000, 176400, 192000];

#[test]
fn clip_edges_keep_their_driven_gain() {
    // Reference fundamentals at 44.1 kHz. The last two effects have
    // non-bandlimited output at the reference and the upper harmonics
    // cannot be compared directly across different host grids.
    for (name, expected, tolerance) in [
        ("ClipOnly", -5.886, 0.03),
        ("ClipOnly2", -5.886, 0.03),
        ("ClipOnly3", -6.404, 0.06),
        ("ClipOnly3Mod", -4.981, 0.03),
        ("ClipSoftly", -6.156, 0.05),
        ("ADClip7", -7.158, 0.05),
        ("ADClip8", -10.878, 0.04),
        ("ADClip9", -6.410, 0.06),
        ("FinalClip", -6.592, 0.415),
        ("OneCornerClip", -8.221, 0.25),
        ("AQuickVoiceClip", -4.476, 0.28),
        ("PeaksOnly", -5.140, 0.24),
    ] {
        let d = find(name);
        let controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let mut fx = load_small(d);
        for process in [Vst3::process, Vst3::process_f32] {
            for rate in RATES {
                fx.reset();
                let n = rate / 10;
                let phase: Vec<_> = (0..n)
                    .map(|k| (TAU * 6010. * k as f64 / rate as f64).sin_cos())
                    .collect();
                let mut l: Vec<_> = phase.iter().cycle().take(3 * n).map(|p| 2. * p.0).collect();
                let mut r: Vec<_> = phase
                    .iter()
                    .cycle()
                    .take(3 * n)
                    .map(|p| 1.7 * p.1)
                    .collect();
                for (left, right) in l.chunks_mut(317).zip(r.chunks_mut(317)) {
                    process(&mut fx, rate as f64, &controls, left, right);
                }
                let (mut a, mut b) = (0., 0.);
                for (&x, &(s, c)) in l[2 * n..].iter().zip(&phase) {
                    a += x * s;
                    b += x * c;
                }
                let gain = 20. * (a.hypot(b) / n as f64).log10();
                assert!(
                    (gain - expected).abs() < tolerance,
                    "{name} at {rate} Hz gave {gain} dB"
                );
                assert!(r.iter().all(|x| x.is_finite()));
            }
        }
    }
}

#[test]
fn stacked_clipping_keeps_its_level_in_the_top_octave() {
    // The active stages nearly cancel the fundamental here. Compare
    // total energy to include the low-frequency products of clipping.
    let mut fx = load_small(find("ADClip8"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in RATES {
            fx.reset();
            let n = rate / 10;
            let mut l: Vec<_> = (0..3 * n)
                .map(|k| 2. * (TAU * 15070. * (k % n) as f64 / rate as f64).sin())
                .collect();
            let mut r = vec![0.; l.len()];
            for (left, right) in l.chunks_mut(347).zip(r.chunks_mut(347)) {
                process(&mut fx, rate as f64, &[0.57, 0.87, 0.75], left, right);
            }
            let rms =
                10. * (l[2 * n..].iter().map(|x| x * x).sum::<f64>() / (2. * n as f64)).log10();
            assert!((rms + 4.229).abs() < 0.21, "{rate} Hz gave {rms} dB");
        }
    }
}

#[test]
fn unclipped_samples_keep_full_bandwidth_and_exact_delay() {
    for name in ["ClipOnly", "ClipOnly2", "ClipOnly3Mod", "OneCornerClip"] {
        let d = find(name);
        let controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let mut fx = load_small(d);
        for process in [Vst3::process, Vst3::process_f32] {
            for rate in [
                44100., 47933.625, 48000., 88199., 88200., 96000., 132300., 176400., 192000.,
            ] {
                fx.reset();
                let delay = d.latency_at(rate) as usize;
                let expected = if name == "OneCornerClip" {
                    0
                } else {
                    (rate / 44100.).ceil() as usize
                };
                assert_eq!(delay, expected);
                let dry: [f64; 257] =
                    std::array::from_fn(|k| if k % 2 == 0 { 0.875 } else { -0.75 });
                let (mut l, mut r) = (dry, dry.map(|x| -x * 0.5));
                for (left, right) in l.chunks_mut(7).zip(r.chunks_mut(7)) {
                    process(&mut fx, rate, &controls, left, right);
                }
                assert!(l[..delay].iter().all(|&x| x == 0.));
                for (i, (&a, &b)) in l[delay..].iter().zip(&r[delay..]).enumerate() {
                    assert_eq!((a, b), (dry[i], -dry[i] * 0.5), "{name} at {rate} Hz");
                }
            }
        }
    }
}
