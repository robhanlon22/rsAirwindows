//! ShortBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<State,2>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    asymmetry: [f64; 2],
}

struct Curve {
    step: f64,
    drive: f64,
    bend: f64,
    release: f64,
}

impl Curve {
    fn new(control: f32, rate: f64) -> Self {
        let amount = f64::from(control) * 2.0 - 1.0;
        let step = 44100. / rate;
        let drive = amount.powf(3.0) * 0.001;
        // Ease into positive feedback across the same small interval
        // where the centered control releases its prior asymmetry.
        let bend = 0.5 * (amount.max(0.0).powi(2) / math::NEAR_DC).min(1.0);
        let release = math::release_near_dc(1.0, amount * amount).powf(step);
        Self {
            step,
            drive,
            bend,
            release,
        }
    }

    // Advance the whole recurrence in physical time. Scaling excitation
    // alone changes the balance with the sine's level-dependent damping.
    #[inline]
    fn update(&self, before: f64, next: f64) -> f64 {
        let target = (next / 64.).sin() * 64.;
        if self.step == 1. {
            target
        } else {
            before + (target - before) * self.step
        }
    }

    #[inline]
    fn shape(&self, input: f64, memory: &mut f64) -> f64 {
        // For |x| <= 1 and |s| <= 1/4, |2xs| cannot exceed 1/2.
        // Even the largest step adds less than 0.003 to |s| here.
        if (input.abs().max(memory.abs() * 4.0) > 1.0) | (self.release < 1.0) {
            return self.shape_with_feedback_checks(input, memory);
        }
        let correction = 2.0 * input * input * *memory;
        let output = input + correction;
        let next = *memory + (output - output.sin()) * self.drive;
        *memory = self.update(*memory, next);
        output
    }

    #[cold]
    fn shape_with_feedback_checks(&self, input: f64, memory: &mut f64) -> f64 {
        let ratio = 2.0 * input * *memory;
        let excess = ratio.abs() - (1.0 - self.bend);
        let output = if excess > 0.0 {
            // With positive feedback, x + 2x²s turns back on one
            // polarity at |2xs| = 1/2. Continue along both tangents
            // and use the resulting coefficient in the feedback loop.
            // Reverse drive keeps the original curve until |2xs| = 1.
            let edge = if ratio > 0.0 { 2.0 * input } else { 0.0 };
            let offset = self.bend * self.bend / (excess + self.bend);
            let y = edge - input.abs().copysign(*memory) * offset;
            *memory = (y - input) / (2.0 * input * input);
            y
        } else {
            input + 2.0 * input * input * *memory
        };
        let next = *memory + (output - output.sin()) * self.drive;
        // Don't store a correction that could reverse the same
        // signal level on the very next frame.
        let next = if (next * input).abs() > 0.5 {
            0.5_f64.copysign(next) / input.abs()
        } else {
            next
        };
        *memory = self.update(*memory, next);
        if self.release < 1.0 {
            *memory = noise::flush_tiny(*memory * self.release);
        }
        output
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control, mix] = params;
        let curve = Curve::new(control, sample_rate);
        let wet = f64::from(mix);
        let bypass = curve.drive == 0.0 && self.asymmetry == [0.0; 2];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let shaped = if bypass {
                dry
            } else {
                std::array::from_fn(|ch| curve.shape(dry[ch], &mut self.asymmetry[ch]))
            };
            [*l, *r] = self.noise.output(math::mix(dry, shaped, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_curve_matches_checked_feedback_in_its_monotonic_range() {
        for amount in [0., 0.45, 0.5, 0.52, 0.875, 1.] {
            let curve = Curve::new(amount, 44_100.);
            for probe in [-1., -0.01, 1e-12, 0.75, 1.] {
                for initial in [-0.25, -0.12, 0., 0.25] {
                    let mut direct = initial;
                    let mut checked = initial;
                    assert_eq!(
                        curve.shape(probe, &mut direct),
                        curve.shape_with_feedback_checks(probe, &mut checked)
                    );
                    assert_eq!(direct, checked);
                }
            }
        }
    }

    #[test]
    fn strong_positive_feedback_preserves_polarity() {
        let mut effect = State::default();
        let mut peak = 0.0_f64;
        for start in (0..44_100).step_by(100) {
            let source: [f64; 100] = std::array::from_fn(|i| {
                0.9 * ((start + i) as f64 * std::f64::consts::TAU * 220. / 44_100.).sin()
            });
            let mut left = source;
            let mut right = source.map(|x| -x);
            effect.render(Precision::Double, 44_100., &[1.; 2], &mut left, &mut right);
            for ((x, l), r) in source.into_iter().zip(left).zip(right) {
                if x.abs() > 1e-9 {
                    assert!(x * l >= 0. && x * r <= 0.);
                    assert!(l.abs().max(r.abs()) <= 2. * x.abs());
                }
                peak = peak.max(l.abs());
            }
        }
        assert!(peak > 1.3 && peak < 1.4, "peak {peak}");
    }

    #[test]
    fn reverse_drive_keeps_the_original_asymmetric_transfer_until_inversion() {
        let curve = Curve::new(0., 44_100.);
        let mut memory = 0.;
        let mut expected = 0.0_f64;
        for i in 0..88_000 {
            let x: f64 = if i % 200 < 25 { 1. } else { -1. / 7. };
            let y = x + 2. * x * x * expected;
            expected += (y - y.sin()) * (-0.001);
            expected = (expected / 64.).sin() * 64.;
            assert_eq!(curve.shape(x, &mut memory), y);
        }
        assert_eq!(curve.shape(2., &mut memory), 0.);
    }

    #[test]
    fn opposite_polarities_do_not_cancel_in_the_tangent_calculation() {
        let curve = Curve::new(1., 44_100.);
        let result = curve.shape(-1e20, &mut 0.27);
        assert!((result + 0.125 / 0.27).abs() < 1e-14, "{result}");
        for drive in [0., 1.] {
            let curve = Curve::new(drive, 44_100.);
            let mut memory = 0.;
            let level = f64::from(f32::MAX);
            for x in [level, -level, level, level, -level] {
                let y = curve.shape(x, &mut memory);
                assert!(y.is_finite() && y * x >= 0. && y.abs() <= 2. * level);
            }
            assert_eq!(curve.shape(0.125, &mut memory), 0.125);
        }
    }

    #[test]
    fn crossing_center_does_not_switch_abruptly_between_curves() {
        for input in [-1., 1.] {
            let render = |amount| Curve::new(amount, 44_100.).shape(input, &mut 0.51);
            let centered = render(0.5);
            for amount in [0.5_f32.next_up(), 0.5_f32.next_down()] {
                assert!((render(amount) - centered).abs() < 1e-8);
            }
        }
    }
}
