#[inline]
pub fn scale(sample_rate: f64) -> f64 {
    (1.0 / 44100.0) * sample_rate
}

/// Join two responses with zero slope at both endpoints.
/// Values outside the unit interval select one endpoint exactly.
#[inline]
pub fn smoothstep(x: f64) -> f64 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Largest magnitude across the channels of a single frame.
#[inline]
pub(crate) fn peak<const N: usize>(frame: [f64; N]) -> f64 {
    frame.into_iter().map(f64::abs).fold(0.0, f64::max)
}

/// Feedback release for a quiet input, independently on each channel.
/// The peak decays over about 12 ms so zero crossings leave the feedback
/// alone. Below one 16-bit step, gradually favor the incoming signal.
#[inline]
pub(crate) fn quiet_release(peak: &mut f64, input: f64, scale: f64) -> f64 {
    const QUIET: f64 = 1.0 / 32768.0;
    let decay = *peak * (1.0 - 1.0 / (512.0 * scale));
    *peak = crate::noise::flush_tiny(decay.max(input.abs().min(1.0)));
    if *peak >= QUIET {
        return 0.0;
    }
    let depth = 1.0 - *peak / QUIET;
    depth * depth / (128.0 * scale)
}

/// Let an inactive filter forget its last sample without a hard step.
/// After 1,024 updates its contribution has fallen by about 70 dB.
/// Stop below the signal floor before the stored value can go subnormal.
#[inline]
pub fn release(previous: f64) -> f64 {
    release_near_dc(previous, 0.0)
}

/// Ease a disabled compressor back to unity. Snap the final small
/// difference to zero before rounding can hold the gain just below 1.
#[inline]
pub fn release_to_unity(gain: f64) -> f64 {
    let difference = gain - 1.0;
    if difference.abs() < 1e-12 {
        1.0
    } else {
        1.0 + release(difference)
    }
}

/// Upper coefficient for additional damping in an almost closed filter.
pub const NEAR_DC: f64 = 1.0 / 50_000.0;

/// Let a nearly closed filter release audio captured at a higher
/// cutoff. The extra damping tapers to zero with zero slope at 0.00002,
/// below 0.62 Hz for a first-order low-pass at 192 kHz.
#[inline]
pub fn release_near_dc(previous: f64, coefficient: f64) -> f64 {
    if coefficient >= NEAR_DC {
        return previous;
    }
    if previous.abs() < 1.0e-30 {
        return 0.0;
    }
    let depth = 1.0 - coefficient / NEAR_DC;
    previous * (1.0 - depth * depth / 128.0)
}

/// A low-pass with a cutoff that can close under automation. A tiny
/// coefficient can otherwise retain an offset for minutes.
#[inline]
pub fn one_pole(previous: f64, input: f64, amount: f64) -> f64 {
    // For example, a cutoff derived from sin(π) can be nonzero while
    // the feedback multiplier rounds to exactly one.
    let feedback = 1.0 - amount;
    if feedback == 1.0 {
        release(previous)
    } else {
        release_near_dc(previous, amount) * feedback + input * amount
    }
}

/// A one-pole section calibrated at 44.1 kHz. Replace its unit delay
/// with the all-pass (q + z^-1)/(1 + q*z^-1) before solving the loop.
/// The original feedthrough and both endpoints are preserved. The delay
/// memory and the filtered output are different at higher rates.
#[derive(Clone, Copy, Debug)]
pub struct Lowpass {
    amount: f64,
    weight: f64,
    warp: f64,
}

impl Lowpass {
    #[inline]
    pub fn new(amount: f64, rate: f64) -> Self {
        let warp = (44100. - rate) / (44100. + rate);
        Self::with_warp(amount, warp)
    }

    #[inline]
    pub(crate) fn with_warp(amount: f64, warp: f64) -> Self {
        let weight = amount / (1. - warp * (1. - amount));
        Self {
            amount,
            weight,
            warp,
        }
    }

    #[inline]
    pub fn process(self, state: &mut f64, input: f64) -> f64 {
        if self.amount < NEAR_DC {
            // Include the release in the feedback factor *before*
            // substituting the all-pass. Releasing the delay memory
            // per host frame would shorten the tail at high rates.
            let depth = 1. - self.amount / NEAR_DC;
            let retain = 1. - depth * depth * (3. - 2. * depth) / 128.;
            let b = (1. - self.amount) * retain;
            let previous = if state.abs() < 1e-30 { 0. } else { *state };
            let output =
                (previous * b * (1. - self.warp) + input * self.amount) / (1. - self.warp * b);
            *state = output + self.warp * (output - previous);
            return output;
        }
        self.follow(state, input)
    }

    /// A detector gain keeps its value in silence. It holds
    /// at zero bandwidth and must approach that hold continuously.
    #[inline]
    pub(crate) fn follow(self, state: &mut f64, input: f64) -> f64 {
        let previous = *state;
        let output = previous * (1. - self.weight) + input * self.weight;
        *state = output + self.warp * (output - previous);
        output
    }
}

/// Above the cubic's outer zero, a feedback sample can flip sign and grow
/// without bound. Clear only the unstable excursion before it contaminates
/// the rest of the delay network.
#[inline]
pub fn cubic_feedback(state: &mut f64, frequency: f64) {
    let x = *state;
    if x * x * frequency >= 2.0 {
        *state = 0.0;
    } else {
        *state -= x * x * x * frequency;
    }
}

/// Fade in cascaded filters one at a time. For example, a four-stage chain
/// at 0.625 has two full stages, a half-wet third and a bypassed fourth.
#[inline]
pub fn stage_mix<const N: usize>(amount: f64) -> [f64; N] {
    let depth = amount * N as f64;
    std::array::from_fn(|stage| (depth - stage as f64).clamp(0.0, 1.0))
}

// A gain of 0.5 normalizes each four-line Householder matrix. Beyond
// |sample| = 2.9 the original attenuation turned negative, then exceeded
// unity loop gain at 5.4. Stop at zero to prevent runaway feedback.
#[inline]
pub fn infinity_feedback_gain(sample: f64) -> f64 {
    (0.5 - (sample.abs() - 0.4).max(0.0) * 0.2).max(0.0)
}

/// Linear dry/wet balance. A fully wet signal skips the arithmetic so even
/// the sign of a zero-valued sample is preserved.
#[inline]
pub fn mix(dry: [f64; 2], processed: [f64; 2], wet: f64) -> [f64; 2] {
    if wet == 1.0 {
        processed
    } else {
        std::array::from_fn(|i| processed[i] * wet + dry[i] * (1.0 - wet))
    }
}

/// A signed geometric mean with the Soar control shared by
/// SquareRoot, SweetWide and LRConvolve2.
#[derive(Clone, Copy, Debug)]
pub struct Soar {
    threshold: f64,
    bias: f64,
}

impl Soar {
    pub fn new(control: f64) -> Self {
        let threshold = 0.3 - control * 0.3;
        Self {
            threshold,
            bias: threshold * threshold,
        }
    }

    #[inline]
    pub fn level(self, input: f64) -> f64 {
        input.abs() + self.bias
    }

    /// Match a sample to a positive reference level. Keep the order of
    /// division and multiplication in the original transfer curve.
    #[inline]
    pub fn match_level(self, input: f64, reference: f64) -> f64 {
        if input == 0. {
            return 0.;
        }
        let level = self.level(input);
        let magnitude = (reference / level).sqrt() * level - self.threshold;
        if magnitude > 0. {
            magnitude.copysign(input)
        } else {
            0.
        }
    }
}

/// The center of this control plays both signals at unity. The first half
/// fades in the effect, the second half fades out the direct signal.
#[derive(Debug)]
pub struct WetDry {
    wet: f64,
    dry: f64,
}

impl WetDry {
    pub fn new(control: f32) -> Self {
        let wet = f64::from(control) * 2.0;
        Self {
            wet: wet.clamp(0.0, 1.0),
            dry: (2.0 - wet).clamp(0.0, 1.0),
        }
    }

    #[inline]
    #[must_use]
    pub fn ramped(&self, controls: &mut crate::ramp::Controls<2>, rate: f64) -> Self {
        let [wet, dry] = controls.follow([self.wet, self.dry], rate);
        Self { wet, dry }
    }

    #[inline]
    pub fn mix(&self, wet: [f64; 2], dry: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|ch| wet[ch] * self.wet + dry[ch] * self.dry)
    }
}

#[cfg(test)]
mod tests {
    use super::{Lowpass, Soar};

    #[test]
    fn near_dc_releases_audio_and_holds_the_level_at_design_speed() {
        let reference = (127_f64 / 128.).powi(147);
        for rate in [44100., 48000., 88200., 96000., 176400., 192000.] {
            for amount in [0., f64::from(f32::MIN_POSITIVE), 1e-9] {
                let mut audio = 1.;
                let mut gain = 1.;
                let pole = Lowpass::new(amount, rate);
                for _ in 0..(rate / 300.) as usize {
                    pole.process(&mut audio, 0.);
                    pole.follow(&mut gain, 0.);
                }
                assert!((audio - reference).abs() < 2e-6, "{rate} Hz: {audio}");
                assert!((gain - 1.).abs() < 2e-7, "{rate} Hz: {gain}");
            }
        }
    }

    #[test]
    fn soar_preserves_sign_and_stops_at_zero() {
        let full = Soar::new(1.0);
        for x in [-0.25, 0.25] {
            assert_eq!(full.match_level(x, 1.0), x * 2.0);
            assert_eq!(full.match_level(x, 0.0), 0.0);
        }
        let gated = Soar::new(0.0);
        for x in [-0.25, 0.25] {
            assert_eq!(gated.match_level(x, gated.level(0.01)), 0.0);
        }
        // Bias alone can exceed the threshold next to a loud sample.
        for curve in [full, gated] {
            assert_eq!(curve.match_level(0.0, curve.level(1.0)), 0.0);
        }
    }
}
