//! Discrete controls and native filter clocks. Compare from the first
//! frame, including the block after a one-frame excursion.
use super::Case;

fn tone(i: u32) -> [f64; 2] {
    let t = f64::from(i);
    [
        0.0625 * (0.39 * t + 0.127).sin(),
        -0.04 * (0.23 * t + 0.5).cos(),
    ]
}

pub(super) fn cases(cases: &mut Vec<Case>) {
    for name in ["Slew", "GoldenSlew"] {
        // Both slope limiters run natively at 192 kHz. Hold the last
        // voltage before the step, then release for just one frame.
        cases.push(
            Case::new(name, 192_000)
                .block(63, &[0.], |_| [0.125, -0.0625])
                .block(8, &[1.], |_| [0.125, -0.0625])
                .block(512, &[1.], |_| [0.25, -0.1875])
                .block(1, &[0.], |_| [0.25, -0.1875])
                .block(80, &[1.], tone),
        );
    }

    cases.push(
        Case::new("BitShiftGain", 48_000)
            .block(17, &[0.5], tone)
            .block(1, &[1.], |_| [1. / 131_072., -1. / 262_144.])
            .block(19, &[0.25], tone)
            .block(8, &[0.53125], tone),
    );
    cases.push(
        Case::new("BitShiftPan", 48_000)
            .block(17, &[0.5, 0.625], tone)
            .block(1, &[0.5, 0.625_f32.next_up()], tone)
            .block(19, &[1., 0.25], tone)
            .block(3, &[0., 1.], tone),
    );
    cases.push(
        Case::new("BitDualPan", 48_000)
            .block(17, &[0.5, 0., 0.5, 1.], tone)
            .block(1, &[0.5, 1., 0.5, 0.], tone)
            .block(19, &[1., 0.25, 0.5, 0.75], tone)
            .block(3, &[0., 1., 0., 0.], tone),
    );

    // The other four controls have ramps. A one-frame first block
    // lands them on the same exactly representable values in both paths.
    let stage = |order| [0.25, order, 0.5, 1., 1.];
    cases.push(
        Case::new("Fracture2", 48_000)
            .block(1, &stage(0.), tone)
            .block(33, &stage(0.75_f32.next_down()), tone)
            .block(1, &stage(0.75), tone)
            .block(49, &stage(0.25), tone),
    );

    // Short programmed notes, fixed tap levels. Keep the recording
    // away from the original mirrored buffer's one-sample wrap bug.
    let delay = |time| [time, 1., 1., 1., 1.];
    cases.push(
        Case::new("PurestEcho", 44_100)
            .block(1, &delay(0.05), |_| [1e-12; 2])
            .block(287, &delay(0.05), tone)
            .block(31, &delay(0.074), tone)
            .block(1, &delay(0.046), tone)
            .block(65, &delay(0.06), tone),
    );

    for rate in [44_100, 88_200, 192_000] {
        // At twice the base rate, the 16 kHz signal lies between
        // the original cutoff and the old fixed 44.1 kHz tuning.
        let treble = |i| {
            let phase = f64::from(i) * std::f64::consts::TAU * 16_000. / f64::from(rate) + 0.31;
            [0.125 * phase.sin(), -0.25 * phase.cos()]
        };
        cases.push(
            Case::new("Isolator", rate)
                .block(513, &[0.75, 0., 1.], treble)
                .block(1, &[0.75, 1., 0.], treble)
                .block(27, &[0.75, 1., 1.], treble)
                .block(61, &[0.75, 0., 0.5], treble),
        );
    }
    filters(cases);
    distortion(cases);
    tape(cases);
}

fn distortion(cases: &mut Vec<Case>) {
    // Cross both thresholds where a new averaging stage follows the
    // waveshaper. Hold Mode to isolate the response from the safety fade.
    for (rate, mode) in [
        (44_100, 0.),
        (96_000, 0.25),
        (99_999, 0.5),
        (100_000, 0.5),
        (149_999, 0.75),
        (150_000, 0.75),
        (192_000, 1.),
    ] {
        let controls = [0.8, mode, 0.375, 0.75];
        cases.push(
            Case::new("Distortion", rate)
                .block(1, &controls, |_| [0.75, -0.5])
                .block(131, &controls, |i| {
                    let t = f64::from(i);
                    [
                        0.75 * (0.29 * t).cos() + 0.125 * (1.83 * t).sin(),
                        -0.625 * (0.3 + 0.57 * t).cos(),
                    ]
                }),
        );
    }
}

fn tape(cases: &mut Vec<Case>) {
    // Cross both changes of averaging depth, including the sample
    // immediately before each change. The largest transitions drive
    // the extrapolating mix past one on the faster clocks.
    for rate in [44_100, 88_199, 88_200, 176_399, 176_400, 192_000] {
        let input = |i| {
            let phase = f64::from(i) * std::f64::consts::TAU * 17_000. / f64::from(rate);
            [0.75 * (phase + 0.17).cos(), -0.25 * (phase + 0.38).sin()]
        };
        cases.push(Case::new("TapeHack2", rate).block(1027, &[0.5, 0.5, 0.75], input));
    }
    // Hold Flutter and Head Bump off so the original noise draw order
    // agrees with the isolated clip seed. Test both the tape transfer
    // and the slew ceiling on the single-frame-delayed output.
    for name in ["ToTape9", "ToTape9Mono"] {
        // Exercise the deck as well, with Flutter, Bias and Head Bump.
        cases.push(Case::new(name, 96_000).block(28_800, &[0.32; 9], |i| {
            let phase = f64::from(i) * std::f64::consts::TAU * 1390. / 96_000.;
            [0.025 * (phase + 0.37).sin(), -0.02 * (phase + 0.17).cos()]
        }));
        for rate in [48_000, 96_000, 192_000] {
            let controls = [0.5, 0.5, 0.5, 0., 0.5, 0.5, 0., 0.5, 1.];
            cases.push(Case::new(name, rate).block(127, &controls, tone).block(
                853,
                &controls,
                |i| {
                    let x = if i % 11 < 4 { 0.625 } else { -0.5 };
                    [x, -0.25 * x]
                },
            ));
        }
    }
}

fn filters(cases: &mut Vec<Case>) {
    // Unlike v1 these interleaved poles track host samples. Neutral
    // tightness avoids the extra offset in Lowpass2's double path.
    for name in ["Highpass2", "Lowpass2"] {
        for (rate, cutoff, hz) in [(96_000, 1., 31_000.), (192_000, 0.5, 20_000.)] {
            let signal = |i| {
                let phase = f64::from(i) * std::f64::consts::TAU * hz / f64::from(rate) + 0.31;
                [0.125 * phase.sin(), -0.25 * phase.cos()]
            };
            cases.push(Case::new(name, rate).block(1537, &[cutoff, 0.5, 1., 1.], signal));
        }
    }

    // Start the cutoff jump with negligible stored energy. This tests
    // the edit without asking the port to replay unstable old feedback.
    // Then switch the wet contribution during live audio.
    let quiet = |_| [1e-12, -1e-12];
    for name in ["YNotBandpass", "YNotHighpass", "YNotLowpass", "YNotNotch"] {
        let knobs = |freq, wet| [0.1, freq, 0.31, 0.16, 0.75, wet];
        cases.push(
            Case::new(name, 44_100)
                .block(73, &knobs(0.23, 1.), quiet)
                .block(53, &knobs(0.74, 1.), tone)
                .block(1, &knobs(0.74, 0.), tone)
                .block(19, &knobs(0.74, 1.), tone),
        );
    }
    for name in ["ZBandpass", "ZHighpass", "ZLowpass", "ZNotch"] {
        // Near unity trim isolates the switch from ZHighpass's
        // duplicate input gain in the original double path.
        let knobs = |freq, depth| [0.1, freq, 0.1, depth];
        cases.push(
            Case::new(name, 44_100)
                .block(73, &knobs(0.23, 0.5), quiet)
                .block(53, &knobs(0.74, 0.5), tone)
                .block(1, &knobs(0.74, 0.), tone)
                .block(19, &knobs(0.74, 0.5), tone),
        );
    }
    let region = |first, wet| [0.1, first, 0.54, 0.25, wet];
    cases.push(
        Case::new("ZRegion", 44_100)
            .block(73, &region(0.23, 1.), quiet)
            .block(53, &region(0.74, 1.), tone)
            .block(1, &region(0.74, 0.), tone)
            .block(19, &region(0.74, 1.), tone),
    );
}
