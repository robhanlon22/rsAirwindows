//! Compare documented attack, pause, quantization and monitor behavior.
use super::Case;
use std::f64::consts::{PI, TAU};

pub(super) fn cases(cases: &mut Vec<Case>) {
    // At the minimum crossover frequencies the original delays are
    // 2,047 frames apiece, so both versions can be compared directly.
    // Keep real bass under the treble and check both sides of Mid's mute.
    for mid in [0., 0.000051] {
        cases.push(
            Case::new("BezEQ2", 44_100).block(16_384, &[1., 0., mid, 0., 0.75], |i| {
                let x = if i % 2 == 0 { 0.25 } else { -0.125 };
                [x, -0.5 * x]
            }),
        );
    }

    // Check native-rate crossover timing at ordinary settings as well
    // as the long endpoint delays. The original can lose the first
    // frame at a zero upper predelay; start at zero to compare the
    // crossover behavior rather than this corrected startup defect.
    for rate in [44_100, 48_000, 88_200, 96_000, 176_400, 192_000] {
        cases.push(
            Case::new("BezEQ2", rate).block(8192, &[0.57, 0.75, 0.8, 0.25, 0.3], |i| {
                let t = TAU * f64::from(i) / f64::from(rate);
                [0.25 * (t * 997.).sin(), 0.125 * (t * 3711.).sin()]
            }),
        );
    }

    // Let the VST constructor's Highpass chase settle on a quiet input.
    // The last pair sees DC on the left (Fs/3), a tone on the right
    // (Fs/4). Use different levels to exercise Capacitor2's modulation.
    for (name, params) in [
        ("Capacitor", &[1., 0.5, 1.][..]),
        ("Capacitor2", &[1., 0.5, 0.75, 1.][..]),
    ] {
        for rate in [48_000, 192_000] {
            cases.push(
                Case::new(name, rate)
                    .block(127, params, |_| [1e-12, -1e-12])
                    .block(2048, params, |i| {
                        let l = if i % 3 == 0 { 0.25 } else { -0.125 };
                        let r = if i % 4 < 2 { 0.1875 } else { -0.1875 };
                        [l, r]
                    }),
            );
        }
    }

    // A pair of ordinary tones builds up enough rounding error to
    // distinguish Channel5's float bus from one-sample feedback.
    cases.push(Case::new("Channel5", 44_100).defaults(8192, |i| {
        let t = TAU * f64::from(i) / 44_100.;
        [0.25 * (t * 997.).cos(), 0.375 * (t * 3511.).sin()]
    }));

    cases.push(
        Case::new("Podcast", 44_100)
            .defaults(4410, |i| {
                let n = f64::from(i);
                let x = 0.95 * (n / 1000. + 0.001).min(1.) * (TAU * n / 44. + 0.2).cos();
                [x, -x]
            })
            .defaults(44_100, |_| [1e-12, -1e-12])
            .defaults(32, |_| [0.125, -0.125]),
    );
    // At full Boost a short hit can push the last stage below 0.05
    // while the complete chain still has a healthy gain above 0.25.
    cases.push(
        Case::new("Podcast", 44_100)
            .block(17, &[1., 1.], |i| {
                let l = if i < 7 { 0.9 } else { 1e-12 };
                let r = if (9..13).contains(&i) { -0.6 } else { -0.048 };
                [l, r]
            })
            .block(44_100, &[1., 1.], |_| [1e-12, -1e-12])
            .block(256, &[1., 1.], |_| [0.125, -0.125]),
    );
    // The cold gain is just under 10. Both peaks stay below full scale.
    cases.push(
        Case::new("Point", 44_100).block(44_100, &[0.5, 0.95, 0.3], |i| {
            let n = f64::from(i % 22_050);
            let x = 0.1 * (TAU * 80. * n / 44_100.).cos() * (-n / 2000.).exp();
            [x, -0.75 * x]
        }),
    );
    for name in ["Gatelope", "Gatelinked"] {
        let controls = [0.25, 0., 0., 1., 1.];
        cases.push(
            Case::new(name, 44_100)
                // A closed gate must reject the quiet offset. A permanent
                // bypass would pass the subsequent attack too.
                .block(44_100, &controls, |_| [0.001, -0.001])
                .block(8, &controls, |_| [0.25, -0.03125])
                .block(512, &controls, |_| [1e-12; 2]),
        );
    }
    cases.push(
        Case::new("Beam", 44_100).block(8192, &[0., 0.5, 0.75], |i| {
            // One tone stays just below half a step, the other decays across it.
            // Use float inputs on both paths to keep candidate ties exact.
            let n = f64::from(i);
            let x = if i == 0 {
                0.125
            } else {
                f64::from(0.0625_f32.next_down()) * (TAU * n / 18.).cos()
            };
            let y = 0.125 * (-n / 3000.).exp() * (TAU * 2451. * n / 44_100.).cos();
            [x, y].map(|sample| f64::from(sample as f32))
        }),
    );

    // 1e-21 lies below the roundoff gate but above the VST noise guard.
    // The isolated half-cycle must still drive the resonators on its own.
    let pulse = |i| {
        let x = if i < 96 {
            0.25 * (PI * (f64::from(i) + 0.5) / 96.).sin()
        } else {
            1e-21
        };
        [x, -x]
    };
    let hip = [0.5, 0., 0.5, 0.5, 0., 0.5, 0.125, 1., 1., 1.];
    cases.push(Case::new("HipCrush", 96_000).block(4096, &hip, pulse));
    for (name, count) in [("ConsoleHPre", 25), ("ConsoleHChannel", 26)] {
        let console = [
            0.25, 0., 0.5, 0.5, 0.5, 1., 0.5, 0., 0.5, 0.5, 0., 0.5, 0.5, 0., 0.5, 0.25, 1., 1.,
            1., 0.5, 0.5, 0., 1., 0., 0.5, 0.5,
        ];
        // The console fader ramps across the first callback upstream.
        // Land on its held value before the pulse in both implementations.
        cases.push(
            Case::new(name, 96_000)
                .block(1, &console[..count], |_| [1e-21; 2])
                .block(4096, &console[..count], pulse),
        );
    }

    // A clean input has no removed component. At maximum Window the
    // DeCrackle VST and the fixed-latency port share the 99-frame delay.
    for wet in [0., 0.001] {
        let tone = |i| {
            let x = 0.125 * (TAU * 997. * f64::from(i) / 44_100. + 0.3).cos();
            [x, -0.5 * x]
        };
        let noise = [0., 0., 0., 0., 0., 0., 0.25, wet];
        let crackle = [0.5, 1., 1., 0., wet];
        cases.push(Case::new("DeNoise", 44_100).block(1024, &noise, tone));
        cases.push(Case::new("DeCrackle", 44_100).block(1024, &crackle, tone));
    }
}
