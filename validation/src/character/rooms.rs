use super::Case;
use std::f64::consts::TAU;

fn impulse(i: u32) -> [f64; 2] {
    if i == 128 {
        [0.5, -0.25]
    } else {
        [1e-12, -1e-12]
    }
}

pub(super) fn cases(cases: &mut Vec<Case>) {
    transients(cases);
    filters(cases);
    ambience(cases);
    rooms(cases);
    consoles(cases);
}

fn transients(cases: &mut Vec<Case>) {
    for rate in [44_100, 192_000] {
        // One complete discharge, a retrigger, and the unshaped tail.
        cases.push(Case::new("Nikola", rate).block(1536, &[1., 0.75], |i| {
            let x = if i % 733 < 27 { -0.5 } else { 0.5 };
            [x, -0.5 * x]
        }));
    }
    cases.push(Case::new("Aura", 88_200).defaults(1024, impulse));
    cases.push(Case::new("Aura", 192_000).block(4, &[1., 1.], |_| [0.25, -0.25]));
    for size in [64, 481] {
        let wave = |i| {
            let x = 0.2 + 0.05 * (TAU * f64::from(i) / 29.).cos();
            [x, -0.5 * x]
        };
        cases.push(
            Case::new("Meltdown", 48_000)
                // The peak in frame one immediately sets the gain.
                .block(size, &[0.75], wave)
                .block(17, &[0.75], |n| wave(n).map(|x| 0.5 * x))
                // In the third buffer a larger peak in the very last
                // frame sets both ends of the ramp via the tail scan.
                // Frame one must anticipate it even with U088 fixed.
                .block(size, &[0.75], |i| {
                    if i + 1 == size {
                        [0.5, -0.75]
                    } else {
                        [0.0625, -0.125]
                    }
                }),
        );
    }
}

fn filters(cases: &mut Vec<Case>) {
    // Hold the normalized cutoff, including a band above 22 kHz. The
    // alternating banks put the second peak on the other side of Fs/4.
    for name in [
        "Biquad",
        "BiquadDouble",
        "BiquadTriple",
        "BiquadOneHalf",
        "BiquadStereo",
        "BiquadNonLin",
    ] {
        for (rate, frequency) in [(48_000, 0.625), (192_000, 0.875)] {
            let settings = if name == "BiquadNonLin" {
                &[1., frequency, 0.375, 0.5, 1.][..]
            } else if name == "BiquadStereo" {
                &[2. / 3., frequency, 0.05, 1.]
            } else {
                &[0.625, frequency, 0.375, 1.]
            };
            cases.push(Case::new(name, rate).block(2048, settings, impulse));
        }
        if name != "BiquadNonLin" {
            // Verify the actual response above the old conversion band.
            // OneHalf mirrors its low-pass there on alternating samples.
            let mode = if name == "BiquadOneHalf" { 0. } else { 0.35 };
            let params = [mode, 0.5, 0.375, 1.];
            cases.push(Case::new(name, 96_000).block(4096, &params, |i| {
                let x = 0.025 * (TAU * 30_200. * f64::from(i) / 96_000. + 0.17).sin();
                [x, -0.75 * x]
            }));
        }
    }
}

fn ambience(cases: &mut Vec<Case>) {
    // Compare within one traversal of the original buffer. The native
    // wrap and overflow tests exercise the corrected accumulator separately.
    for rate in [44_100, 192_000] {
        cases.push(Case::new("BrightAmbience", rate).block(8192, &[1., 0.5, 0.25], impulse));
    }
    cases.push(Case::new("BrightAmbience2", 96_000).block(8192, &[0., 0., 0., 1.], impulse));
    cases.push(Case::new("BrightAmbience2", 192_000).block(
        8192,
        &[0.2, 0.2, 0.125, 0.75],
        impulse,
    ));
}

fn rooms(cases: &mut Vec<Case>) {
    cases.push(Case::new("MV", 96_000).block(65536, &[0.15, 1., 0., 1., 1.], impulse));
    for name in ["MV", "MV2"] {
        // At zero stages the next frame exposes the exact regen step.
        let p = |regen| [0., 1., regen, 1., 1.];
        cases.push(
            Case::new(name, 44_100)
                .block(73, &p(0.), |_| [0.125, -0.0625])
                .block(1, &p(1.), |_| [0.25, -0.125])
                .block(39, &p(0.125), |_| [1e-12, -1e-12]),
        );
        // Check every boundary, including f32(0.99), which is just
        // above the original double comparison with 0.99.
        let mut steps = Case::new(name, 44_100);
        for boundary in [0.0625_f32, 0.125, 0.25, 0.5, 0.99] {
            for value in [boundary.next_down(), boundary, boundary.next_up()] {
                steps = steps.block(2, &p(value), |i| {
                    let x = if i == 0 { 0.125 } else { -0.0625 };
                    [x, -0.5 * x]
                });
            }
        }
        cases.push(steps);
    }
    for speed in [0.68, 0.8] {
        cases.push(Case::new("Echojam", 96_000).block(4096, &[0.5, 0., speed, 1.], impulse));
    }
    // Choose speeds inside three high-rate subdivisions, including
    // feedback after the first repeat. U212 separately tests lost carry.
    for n in [3., 5., 8.] {
        let speed = (1.0_f64 / (n + 0.25)).powf(44_100. / 96_000.) as f32;
        cases.push(Case::new("Echojam", 96_000).block(8192, &[0.5, 0.6, speed, 1.], impulse));
    }
    // Both generations have a shortest return of 47 × 100 host frames
    // at maximum Size. The original also scales the send with Dry/Wet
    // and damps only two of the eight returns.
    for rate in [96_000, 192_000] {
        cases.push(Case::new("Infinity", rate).block(16_384, &[1., 0., 1., 1.], impulse));
    }
    cases.push(Case::new("Infinity", 48_000).block(8192, &[0.8, 0.6, 0.5, 0.75], impulse));
    cases.push(Case::new("Infinity2", 96_000).block(16_384, &[1., 1., 0., 0., 0., 1.], impulse));
    cases.push(Case::new("NonlinearSpace", 96_000).block(
        32_768,
        &[1., 0.5, 0.5, 0.5, 0.5, 1.],
        impulse,
    ));
}

fn consoles(cases: &mut Vec<Case>) {
    for name in [
        "PurestConsole2Channel",
        "PurestConsole2Buss",
        "Console8ChannelIn",
        "Console8ChannelOut",
        "Console8ChannelHype",
        "Console8SubIn",
        "Console8SubOut",
        "Console8SubHype",
        "Console8BussIn",
        "Console8BussOut",
        "Console8BussHype",
        "Console8LiteChannel",
        "Console8LiteBuss",
    ] {
        let last_unfiltered = if name.starts_with("Purest") {
            60_001
        } else {
            49_000
        };
        for rate in [44_100, 48_000, last_unfiltered] {
            cases.push(
                Case::new(name, rate)
                    .defaults(1, |_| [1e-12; 2])
                    .defaults(2048, |i| {
                        // Exercise the bass detector as well as the top end.
                        // A high tone alone can leave ChannelIn nearly dry.
                        let t = TAU * f64::from(i) / f64::from(rate);
                        let x = 0.025 * (12_000. * t + 0.41).sin() + 0.07 * (60. * t).sin();
                        [x, -0.75 * x]
                    }),
            );
        }
    }
}
