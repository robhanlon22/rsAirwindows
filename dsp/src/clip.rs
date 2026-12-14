//! One-sample lookahead clippers. The original descending delay-line copy
//! propagates the new sample all the way to index zero at every rate. Only
//! that sample and its clipping decisions carry over to the next frame.

use crate::Precision;

#[expect(
    clippy::approx_constant,
    reason = "Airwindows uses this rounded peak angle in its sine shapers"
)]
pub(crate) const SINE_LIMIT: f64 = 1.57079633;

#[inline]
pub(crate) fn sine(input: f64) -> f64 {
    input.clamp(-SINE_LIMIT, SINE_LIMIT).sin()
}

/// The VST float processors round the working sample after each assignment.
/// Their lookahead and the embedded clippers use double precision.
#[inline]
pub(crate) fn working_sample(sample: f64, precision: Precision) -> f64 {
    if precision.is_single() {
        f64::from(sample as f32)
    } else {
        sample
    }
}

/// Keep the original coefficients independent. Some processors round the
/// products differently from multiplying threshold by hardness at runtime.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Curve {
    pub(crate) threshold: f64,
    pub(crate) edge: f64,
    pub(crate) sustain: f64,
    pub(crate) hardness: f64,
    pub(crate) softness: f64,
}

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Lookahead {
    pending: f64,
    clipped_high: bool,
    clipped_low: bool,
}

impl Lookahead {
    pub(crate) fn previous(&self) -> f64 {
        self.pending
    }

    /// Resolve each edge of the pending sample before saving the new one.
    /// The positive pass can change the input to the negative pass during
    /// a sudden polarity reversal. Keep that order even in the float path.
    #[inline]
    pub(crate) fn soft_clip(&mut self, mut input: f64, curve: Curve, precision: Precision) -> f64 {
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

/// The fixed output stage shared by ClipOnly2 and the embedded limiters.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct ClipOnly2(Lookahead);

impl ClipOnly2 {
    const CURVE: Curve = Curve {
        threshold: 0.9549925859,
        edge: 0.7058208,
        sustain: 0.2491717,
        hardness: 0.7390851,
        softness: 0.2609148,
    };

    pub(crate) fn previous(&self) -> f64 {
        self.0.previous()
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        self.process_at_precision(input, Precision::Double)
    }

    #[inline]
    pub(crate) fn process_at_precision(&mut self, input: f64, precision: Precision) -> f64 {
        self.0
            .soft_clip(input.clamp(-4.0, 4.0), Self::CURVE, precision)
    }
}

/// ClipOnly3 uses the current random seed to vary the edge softness. Its
/// callers own the generator and choose when to advance it or add dither.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SlewLimits {
    pub(crate) threshold: f64,
    pub(crate) ceiling: f64,
    pub(crate) variation: f64,
    pub(crate) spacing: u32,
}

impl SlewLimits {
    pub(crate) fn clip_only3(spacing: u32) -> Self {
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
    pub(crate) fn slew_clip(&mut self, mut input: f64, seed: u32, limits: SlewLimits) -> f64 {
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

        // The descending copy also fills the entire slew window with this
        // difference. Measure it before applying the clipped-sample gain.
        let slew = (self.pending - input).abs().max(0.0);
        let output = std::mem::replace(&mut self.pending, input);
        if self.clipped_high || self.clipped_low {
            // The original sums spacing + 1 copies, then divides by spacing.
            // Preserve each addition, including its rounding at higher rates.
            for _ in 0..limits.spacing {
                self.pending += input;
            }
            self.pending /= f64::from(limits.spacing);
        }
        let ceiling = limits.ceiling / (1.0 + slew * 1.3986013);
        output.clamp(-ceiling, ceiling)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
