#[inline]
pub(crate) fn scale(sample_rate: f64) -> f64 {
    (1.0 / 44100.0) * sample_rate
}

/// Above the cubic's outer zero, a feedback sample can flip sign and grow
/// without bound. Clear only the unstable excursion before it contaminates
/// the rest of the delay network.
#[inline]
pub(crate) fn cubic_feedback(state: &mut f64, frequency: f64) {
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
pub(crate) fn stage_mix<const N: usize>(amount: f64) -> [f64; N] {
    let depth = amount * N as f64;
    std::array::from_fn(|stage| (depth - stage as f64).clamp(0.0, 1.0))
}

// A gain of 0.5 normalizes each four-line Householder matrix. Beyond
// |sample| = 2.9 the original attenuation turned negative, then exceeded
// unity loop gain at 5.4. Stop at zero to prevent runaway feedback.
#[inline]
pub(crate) fn infinity_feedback_gain(sample: f64) -> f64 {
    (0.5 - (sample.abs() - 0.4).max(0.0) * 0.2).max(0.0)
}

/// One stage of the sub-bass filter. Prevent exponential growth in the
/// history when the filter receives a large reverb return or a transient.
#[inline]
pub(crate) fn bass_stage(state: &mut f64, input: f64) -> f64 {
    let gain = (0.5 + (input * 0.5).abs()).min(1.0);
    let output = *state + (*state - input).sin() * gain;
    *state = output * gain;
    output
}

/// Linear dry/wet balance. A fully wet signal skips the arithmetic so even
/// the sign of a zero-valued sample is preserved.
#[inline]
pub(crate) fn mix(dry: [f64; 2], processed: [f64; 2], wet: f64) -> [f64; 2] {
    if wet == 1.0 {
        processed
    } else {
        std::array::from_fn(|i| processed[i] * wet + dry[i] * (1.0 - wet))
    }
}
