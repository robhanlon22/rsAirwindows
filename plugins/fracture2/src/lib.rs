//! Fracture2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, ramp};

type Effect = ramp::Continuous<State, 5, 0b11100>;
airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);

// Each stage roughly squares the phase. Retain the last representable
// phase if another stage would overflow and make the final sine undefined.
fn phase(mut sample: f64, stages: i32) -> f64 {
    for _ in 0..stages {
        if sample.abs() > f64::MAX.sqrt() {
            break;
        }
        sample *= sample.abs() + 1.0;
    }
    sample
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Controls {
    density: f64,
    threshold: f64,
    output: f64,
    wet: f64,
}

impl Controls {
    fn apply(self, input: f64, stages: i32) -> f64 {
        let angle = phase(input * self.density, stages);
        let wave = angle.sin();
        let shaped = if angle.abs() > std::f64::consts::FRAC_PI_2 {
            wave * self.threshold + (1.0 - self.threshold).copysign(angle)
        } else {
            wave
        };
        shaped * self.output
    }
}

#[derive(Debug, Default)]
struct State {
    drive: ramp::Crossfade<f64>,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, fracture, threshold, output, wet] = params.map(f64::from);
        let stages = (fracture * 8.0) as i32;
        let controls = Controls {
            density: drive * 10.0,
            threshold,
            output,
            wet,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            // At high orders even adjacent f32 drive values can differ by
            // millions of folds. Blend the two complete waves, not their phases.
            let (a, b, weight) = self.drive.advance(controls.density, rate);
            // Fracture is the one intentionally unsmoothed control.
            // Both Drive endpoints use the new order immediately.
            let wave = |density| {
                let current = Controls {
                    density,
                    ..controls
                };
                dry.map(|x| current.apply(x, stages))
            };
            let start = wave(a);
            let shaped = if a == b {
                start
            } else {
                math::mix(start, wave(b), weight * weight * (3. - 2. * weight))
            };
            [*l, *r] = self
                .noise
                .output(math::mix(dry, shaped, controls.wet), precision);
        }
    }
}

#[test]
fn every_fracture_step_selects_the_complete_wave_immediately() {
    // Only Fracture skips interpolation. Compare against a held order
    // to include all folds and the extreme phases at high settings.
    for rate in [44100., 48000., 192000.] {
        for order in 1..=8 {
            let edge = order as f32 / 8.;
            let below = edge.next_down();
            for (from, to) in [(below, edge), (edge, below)] {
                let run = |initial, target| {
                    let mut fx = Effect::default();
                    let settings = |fracture| [0.75, fracture, 0.91, 0.8, 0.95];
                    let mut left = [0.; 400];
                    let mut right = [0.; 400];
                    for (i, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
                        *l = 0.59 * (0.357 * i as f64 + 0.64).sin();
                        *r = -0.37 * (0.117 * i as f64 + 0.23).cos();
                    }
                    fx.render(
                        Precision::Double,
                        rate,
                        &settings(initial),
                        &mut left[..8],
                        &mut right[..8],
                    );
                    fx.render(
                        Precision::Double,
                        rate,
                        &settings(target),
                        &mut left[8..],
                        &mut right[8..],
                    );
                    [left, right]
                };
                let (target, switched) = (run(to, to), run(from, to));
                for ch in 0..2 {
                    assert_eq!(&switched[ch][8..], &target[ch][8..], "{rate} {from}→{to}");
                }
            }
        }
    }
}
