//! Samples are literal frames in these designs. Exercise the host clocks above
//! 44.1 kHz, away from the safety limits and with no parameter edits.
use super::Case;
use std::f64::consts::TAU;

fn alternating(i: u32) -> [f64; 2] {
    [if i % 2 == 0 { 0.125 } else { -0.125 }; 2]
}

fn tone(period: f64) -> impl Fn(u32) -> [f64; 2] {
    move |i| [0.125 * (TAU * f64::from(i) / period + 0.321).sin(); 2]
}

pub(super) fn cases(cases: &mut Vec<Case>) {
    // Silken's asymmetric native FIR window deliberately changes the
    // dry tap with both controls. Check actual dry timing and wet sound.
    for rate in [44_100, 48_000, 88_200, 96_000, 176_400, 192_000] {
        for settings in [[0., 0.5, 0.5], [0.75, 0.65, 0.7]] {
            cases.push(Case::new("Silken", rate).block(4096, &settings, |i| {
                let t = TAU * f64::from(i) / f64::from(rate);
                [0.25 * (t * 997.).sin(), 0.125 * (t * 3711.).cos()]
            }));
        }
    }

    // The nine-sample Bite window moves the same input's edge into the
    // treble at 88.2 kHz. Check the negative setting independently.
    cases.push(Case::new("Bite", 88_200).block(1764, &[0.75, 1.], tone(14.7)));
    cases.push(Case::new("Bite", 192_000).block(128, &[0.25, 0.75], |i| {
        if i == 13 { [0.125, -0.25] } else { [1e-12; 2] }
    }));

    // Four stages at 96k defaults. Exercise the inverse blend on an even
    // tap and the high-gain 67th tap beyond the old 33-stage limit.
    cases.push(Case::new("Creature", 96_000).defaults(1024, |_| [0.125, -0.1]));
    cases.push(Case::new("Creature", 88_200).block(1024, &[0.41, 0.5, 0.], tone(13.)));
    cases.push(Case::new("Creature", 192_000).block(1024, &[1.; 3], |_| [0.125, -0.25]));

    // Console0's paired one-sample averages progressively open up the
    // same 14.7 kHz signal as the project rate rises.
    for name in ["Console0Channel", "Console0Buss"] {
        for rate in [44_100, 192_000] {
            cases.push(Case::new(name, rate).defaults(1024, tone(f64::from(rate) / 14_700.)));
        }
    }
    // The standalone monitor reports a difference, including at Nyquist.
    cases.push(Case::new("SlewOnly", 88_200).block(512, &[], alternating));

    // Both Nyquist nulls depend on consecutive input. Equal channels avoid
    // upstream Slew4's reuse of the right channel's final fractional depth.
    cases.push(Case::new("Slew2", 88_200).block(512, &[1.], alternating));
    cases.push(Case::new("Slew2", 96_000).block(512, &[0.42], tone(5.)));
    cases.push(Case::new("Slew4", 88_200).block(512, &[0.5], alternating));
    cases.push(Case::new("Slew4", 96_000).block(512, &[0.75], tone(6.)));

    // The four-phase Rat resonator follows the pitch of the project.
    let rat = [0.5, 0.5, 1., 0.5, 0.5, 0.5, 0.5, 0.5, 1.];
    cases.push(Case::new("Energy", 88_200).block(600, &rat, tone(6.)));

    // Synth Hat takes a rectified control voltage. A bipolar square and
    // equal DC drive the same pattern, including the held frames above 64k.
    for rate in [64_000, 88_200, 192_000] {
        cases.push(Case::new("ElectroHat", rate).defaults(4097, |i| {
            [0.125, if i % 200 < 100 { 0.125 } else { -0.125 }]
        }));
    }
    cases.push(Case::new("ElectroHat", 96_000).block(
        513,
        &[0.25, 0.5, 0.75, 0.1, 0.63],
        tone(12.),
    ));

    // A single quiet sample releases the Presence path on the next attack.
    cases.push(
        Case::new("Spiral2", 88_200).block(512, &[1., 0., 1., 0.25, 1.], |i| {
            [if i % 3 == 1 { 1e-12 } else { 0.5 }; 2]
        }),
    );
    cases.push(Case::new("Spiral2", 96_000).block(512, &[0.8, 0.54, 0.83, 0.61, 1.], tone(6.)));

    // One fractional step must span adjacent samples. Only coarse is timed.
    for controls in [[0., 0., 1., 1.], [0.125, 0.85, 0.25, 0.25]] {
        cases.push(
            Case::new("SampleDelay", 96_000).block(2017, &controls, |i| {
                if i == 3 { [0.5, -0.25] } else { [1e-12; 2] }
            }),
        );
    }

    // These settings coincide on a 44.1 kHz grid, but at 96 kHz capture
    // every fourth and every fifth host sample, respectively.
    for reduction in [0.4, 0.44] {
        cases.push(Case::new("Pockey2", 96_000).block(512, &[reduction, 0.66, 0.7], tone(13.)));
    }

    // Seven adjacent samples at 88.2k are half a cycle at 6.3k. Stay below
    // AverMatrix's truncated tenth tap in the unmodified implementation.
    cases.push(Case::new("Average", 88_200).block(512, &[2. / 3., 1.], tone(14.)));
    cases.push(Case::new("AverMatrix", 88_200).block(512, &[2. / 3., 0., 1.], tone(14.)));

    // The deterministic host seeds make the exact draw separation observable
    // in the 16-bit output, including Tape's extra draw after each sample.
    for name in ["PaulDither", "TapeDither"] {
        cases.push(Case::new(name, 96_000).block(3001, &[0., 0.], |_| [0.125, -0.25]));
    }

    // Fractional codes expose the rounding direction and the shaped
    // history across a callback. Start each Raw pair on the side that
    // rounds the empty middle sample down, matching our silence guard.
    for (name, bits) in [("DitherMeDiskers", 16), ("DitherMeTimbers", 24)] {
        let scale = f64::from(1 << (bits - 1));
        let input = |i: u32| {
            let codes = [8.5, -7.75, 3.125, 1.25, 0.875, -0.25, -2.125];
            [
                codes[(i % 7) as usize] / scale,
                codes[(3 * i % 7) as usize] / (2. * scale),
            ]
        };
        cases.push(
            Case::new(name, 192_000)
                .defaults(1, input)
                .defaults(511, |i| input(i + 1)),
        );
        let word = [f32::from(bits == 24), 0.];
        for (raw, sign) in [("RawTimbers", -1.), ("RawGlitters", 1.)] {
            let signal = |i| input(i).map(|x| x * sign);
            cases.push(
                Case::new(raw, 96_000)
                    .block(1, &word, signal)
                    .block(511, &word, |i| signal(i + 1)),
            );
        }
    }

    // The first ClipOnly always looks ahead one sample, even through a run
    // of overs with different signs on the two channels.
    cases.push(Case::new("ClipOnly", 192_000).block(512, &[], |i| {
        let x = [0.125, 1.2, 1.3, 0.5, -0.75, -1.1, 0.25][i as usize % 7];
        [x, -x]
    }));

    // Each rate band adds a two-point average both before and after squaring.
    for rate in [48_000, 88_200, 144_000, 192_000] {
        cases.push(Case::new("Sweeten", rate).block(512, &[1.], tone(9.)));
    }
}
