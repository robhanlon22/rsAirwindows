//! One-sample lookahead clippers. The original descending delay-line copy
//! propagates the new sample all the way to index zero at every rate. Only
//! that sample and its clipping decisions carry over to the next frame.

use crate::Precision;
pub mod clock;
mod differences;
mod timed;
pub use differences::TimedCompensation;
pub use timed::{Timed, TimedClipOnly2, lookahead_latency};

#[expect(
    clippy::approx_constant,
    reason = "Airwindows uses this rounded peak angle in its sine shapers"
)]
pub const SINE_LIMIT: f64 = 1.57079633;

/// Track four successive differences of the signal removed by a nonlinear
/// stage. The higher orders compensate the shaped signal at sharp edges.
#[derive(Debug, Default, Clone)]
pub struct Compensation {
    differences: [f64; 4],
}

impl Compensation {
    pub fn apply(&mut self, dry: f64, shaped: f64) -> f64 {
        self.correct(dry - shaped, shaped)
    }
    pub fn correct(&mut self, mut change: f64, shaped: f64) -> f64 {
        for previous in &mut self.differences {
            change = std::mem::replace(previous, change) - change;
        }
        shaped
            * (1.0
                + self.differences[2].abs() * 0.0618
                + self.differences[3].abs() * -0.05982
                + change.abs() * 0.0206)
    }
}

/// Linear through the knee, then approaches twice the knee. The slope
/// is one on both sides of the join and falls smoothly toward zero.
/// Used for positive expansion gains and for signed overrange samples.
#[inline]
pub fn soft_limit(value: f64, knee: f64) -> f64 {
    debug_assert!(knee > 0.0);
    let level = value.abs();
    if level <= knee {
        value
    } else {
        (2.0 * knee - knee * knee / level).copysign(value)
    }
}

/// Odd polynomial used by the later Dynamics and tape processors.
pub fn soft_saturate(mut sample: f64) -> f64 {
    sample = sample.clamp(-2.305929007734908, 2.305929007734908);
    let square = sample * sample;
    let mut power = sample * square;
    sample -= power / 6.0;
    power *= square;
    sample += power / 69.0;
    power *= square;
    sample -= power / 2530.08;
    power *= square;
    sample += power / 224985.6;
    power *= square;
    sample - power / 9979200.0
}

#[inline]
pub fn sine(input: f64) -> f64 {
    input.clamp(-SINE_LIMIT, SINE_LIMIT).sin()
}

/// The VST float processors round the working sample after each assignment.
/// Their lookahead and the embedded clippers use double precision.
#[inline]
pub fn working_sample(sample: f64, precision: Precision) -> f64 {
    if precision.is_single() {
        f64::from(sample as f32)
    } else {
        sample
    }
}

/// Keep the original coefficients independent. Some processors round the
/// products differently from multiplying threshold by hardness at runtime.
#[derive(Debug, Clone, Copy)]
pub struct Curve {
    pub threshold: f64,
    pub edge: f64,
    pub sustain: f64,
    pub hardness: f64,
    pub softness: f64,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Lookahead {
    pending: f64,
    clipped_high: bool,
    clipped_low: bool,
}

impl Lookahead {
    pub fn previous(&self) -> f64 {
        self.pending
    }

    // Discarding the previous output makes its edge corrections
    // irrelevant when the incoming sample is inside both limits.
    #[inline]
    fn store_in_range(&mut self, input: f64, threshold: f64) -> bool {
        if input.abs() <= threshold {
            self.pending = input;
            self.clipped_high = false;
            self.clipped_low = false;
            true
        } else {
            false
        }
    }

    /// Advance a final intersample stage whose output is discarded.
    #[inline]
    pub fn advance_soft(&mut self, input: f64, curve: Curve) {
        if !self.store_in_range(input, curve.threshold) {
            self.soft_clip(input, curve, Precision::Double);
        }
    }

    /// Resolve each edge of the pending sample before saving the new one.
    /// The positive pass can change the input to the negative pass during
    /// a sudden polarity reversal. Keep that order even in the float path.
    #[inline]
    pub fn soft_clip(&mut self, mut input: f64, curve: Curve, precision: Precision) -> f64 {
        if self.clipped_high {
            self.pending = if input < self.pending {
                curve.edge + input * curve.softness
            } else {
                curve.sustain + self.pending * curve.hardness
            };
        }
        self.clipped_high = input > curve.threshold;
        if self.clipped_high {
            input = working_sample(curve.edge + self.pending * curve.softness, precision);
        }

        if self.clipped_low {
            self.pending = if input > self.pending {
                -curve.edge + input * curve.softness
            } else {
                -curve.sustain + self.pending * curve.hardness
            };
        }
        self.clipped_low = input < -curve.threshold;
        if self.clipped_low {
            input = working_sample(-curve.edge + self.pending * curve.softness, precision);
        }

        std::mem::replace(&mut self.pending, input)
    }
}

/// Resolve a soft clipping transition in both directions. Callers choose
/// whether to emit the corrected previous sample, the current one, or both.
pub fn soften_pair(
    mut previous: f64,
    mut input: f64,
    limit: f64,
    softness: f64,
    mut on_clip: impl FnMut(),
) -> (f64, f64) {
    let edge = limit * (1.0 - softness);
    if previous >= limit {
        on_clip();
        previous = if input < limit {
            edge + input * softness
        } else {
            limit
        };
    }
    if previous <= -limit {
        on_clip();
        previous = if input > -limit {
            -edge + input * softness
        } else {
            -limit
        };
    }
    if input > limit {
        on_clip();
        input = if previous < limit {
            edge + previous * softness
        } else {
            limit
        };
    }
    if input < -limit {
        on_clip();
        input = if previous > -limit {
            -edge + previous * softness
        } else {
            -limit
        };
    }
    (previous, input)
}

/// The fixed output stage shared by ClipOnly2 and the embedded limiters.
#[derive(Debug, Default, Clone, Copy)]
pub struct ClipOnly2(Lookahead);

impl ClipOnly2 {
    /// Bound reconstruction overshoot only after a design-clock ClipOnly2
    /// has returned to the host grid. Apply before any output dither.
    /// The preceding clipper contributes one design frame of latency.
    #[inline]
    pub fn guard_return(sample: f64) -> f64 {
        sample.clamp(-Self::CURVE.threshold, Self::CURVE.threshold)
    }

    const CURVE: Curve = Curve {
        threshold: 0.9549925859,
        edge: 0.7058208,
        sustain: 0.2491717,
        hardness: 0.7390851,
        softness: 0.2609148,
    };

    pub fn previous(&self) -> f64 {
        self.0.previous()
    }

    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        self.process_at_precision(input, Precision::Double)
    }

    #[inline]
    pub fn process_at_precision(&mut self, input: f64, precision: Precision) -> f64 {
        self.0
            .soft_clip(input.clamp(-4.0, 4.0), Self::CURVE, precision)
    }
}

/// ClipOnly3 uses the current random seed to vary the edge softness. Its
/// callers own the generator and choose when to advance it or add dither.
#[derive(Debug, Clone, Copy)]
pub struct SlewLimits {
    pub threshold: f64,
    pub ceiling: f64,
    pub variation: f64,
    pub spacing: u32,
}

impl SlewLimits {
    pub const fn clip_only3(spacing: u32) -> Self {
        Self {
            threshold: 0.9085097,
            ceiling: 0.94,
            variation: 0.076,
            spacing,
        }
    }
}

impl Lookahead {
    #[inline]
    pub fn slew_clip(&mut self, input: f64, seed: u32, limits: SlewLimits) -> f64 {
        let (output, input) = self.slew_pair(input, seed, limits);
        let slew = (output - input).abs().max(0.0);
        let ceiling = limits.ceiling / (1.0 + slew * 1.3986013);
        output.clamp(-ceiling, ceiling)
    }

    /// Advance one intersample visit. Its edge decisions feed the next
    /// visit, but its output-only slew ceiling never reaches the host.
    #[inline]
    pub fn advance_slew(&mut self, input: f64, seed: u32, limits: SlewLimits) {
        if !self.store_in_range(input, limits.threshold) {
            self.slew_pair(input, seed, limits);
        }
    }

    #[inline]
    fn slew_pair(&mut self, mut input: f64, seed: u32, limits: SlewLimits) -> (f64, f64) {
        let noise = 1.0 - f64::from(seed) / crate::noise::UINT_MAX * limits.variation;
        if self.clipped_high {
            self.pending = if input < self.pending {
                limits.threshold * noise + input * (1.0 - noise)
            } else {
                limits.ceiling
            };
        }
        self.clipped_high = input > limits.threshold;
        if self.clipped_high {
            input = limits.threshold * noise + self.pending * (1.0 - noise);
        }

        if self.clipped_low {
            self.pending = if input > self.pending {
                -limits.threshold * noise + input * (1.0 - noise)
            } else {
                -limits.ceiling
            };
        }
        self.clipped_low = input < -limits.threshold;
        if self.clipped_low {
            input = -limits.threshold * noise + self.pending * (1.0 - noise);
        }

        // Return both ends of the slew interval before applying
        // the clipped-sample gain to the next visit's pending value.
        let output = std::mem::replace(&mut self.pending, input);
        if self.clipped_high || self.clipped_low {
            // The original sums spacing + 1 copies, then divides by spacing.
            // Preserve each addition, including its rounding at higher rates.
            for _ in 0..limits.spacing {
                self.pending += input;
            }
            self.pending /= f64::from(limits.spacing);
        }
        (output, input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overload_curve_is_linear_through_the_knee_and_monotone_above_it() {
        for knee in [2.0, 8.0] {
            let mut previous = 0.;
            for i in 0..=4096 {
                let input = knee * f64::from(i) / 256.;
                let limited = soft_limit(input, knee);
                if input <= knee {
                    assert_eq!(limited, input);
                }
                assert!(limited >= previous && limited < 2. * knee);
                assert_eq!(soft_limit(-input, knee), -limited);
                previous = limited;
            }
            assert_eq!(soft_limit(f64::MAX, knee), 2.0 * knee);
            let step = knee * 1e-6;
            let slope = (soft_limit(knee + step, knee) - knee) / step;
            assert!((slope - 1.).abs() < 2e-6);
        }
    }

    #[test]
    fn discarded_visits_preserve_both_edges_through_the_next_output() {
        for spacing in 1..=4 {
            let limits = SlewLimits::clip_only3(spacing);
            let curve = ClipOnly2::CURVE;
            let mut seed = 9_u32;
            let mut fast = [Lookahead::default(); 2];
            let mut full = fast;
            for x in [
                -2.,
                2.,
                -0.,
                -2.,
                -limits.threshold,
                2.,
                limits.threshold,
                2.,
                -curve.threshold,
                -2.,
                curve.threshold,
                0.,
                2.,
                -2.,
                0.25,
                -0.3,
            ] {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                fast[0].advance_slew(x, seed, limits);
                full[0].slew_clip(x, seed, limits);
                fast[1].advance_soft(x, curve);
                full[1].soft_clip(x, curve, Precision::Double);
                for (a, b) in fast.into_iter().zip(full) {
                    assert_eq!(a.previous().to_bits(), b.previous().to_bits());
                    assert_eq!(
                        (a.clipped_low, a.clipped_high),
                        (b.clipped_low, b.clipped_high)
                    );
                }
                // Probe without interrupting a run of discarded visits.
                for y in [-1.25, -0.0, 0.3, 1.25] {
                    let mut a = fast;
                    let mut b = full;
                    assert_eq!(
                        a[0].slew_clip(y, seed, limits).to_bits(),
                        b[0].slew_clip(y, seed, limits).to_bits()
                    );
                    assert_eq!(
                        a[1].soft_clip(y, curve, Precision::Double).to_bits(),
                        b[1].soft_clip(y, curve, Precision::Double).to_bits()
                    );
                }
            }
        }
    }

    #[test]
    fn reverse_polarity_resolves_the_positive_edge_first() {
        let mut clip = ClipOnly2::default();
        assert_eq!(clip.process(-2.0), 0.0);
        let positive = 0.7058208 - 0.7058208 * 0.2609148;
        assert_eq!(clip.process(2.0), -0.7058208 + positive * 0.2609148);
        assert_eq!(clip.previous(), positive);
        assert_eq!(clip.process(2.0), 0.2491717 + positive * 0.7390851);
    }

    #[test]
    fn standalone_float_rounds_the_pending_sample_only() {
        let mut clip = ClipOnly2::default();
        clip.process_at_precision(2.0, Precision::Single);
        let pending = f64::from(0.7058208_f32);
        assert_eq!(clip.previous(), pending);
        assert_eq!(
            clip.process_at_precision(2.0, Precision::Single),
            0.2491717 + pending * 0.7390851
        );
    }

    #[test]
    fn spacing_changes_clipped_gain_but_latency_stays_one_sample() {
        for spacing in 1..=4 {
            let limits = SlewLimits::clip_only3(spacing);
            let mut clip = Lookahead::default();
            assert_eq!(clip.slew_clip(0.125, 0, limits), 0.0);
            assert_eq!(clip.slew_clip(1.0, 0, limits), 0.125);
            let mut expected = limits.threshold;
            for _ in 0..spacing {
                expected += limits.threshold;
            }
            assert_eq!(clip.previous(), expected / f64::from(spacing));
        }
    }
}
