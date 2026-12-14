//! Overload recovery for MidBump resonators and the corresponding ConsoleR EQ.

/// Return the last smoothing tap at the current gain. A rapid frequency or Q
/// change can amplify energy left by the old tuning by five orders of magnitude.
/// When a band exceeds 18 dB of headroom, attenuate the entire resonator
/// together so it releases naturally. Leave the dry signal and other bands alone.
#[inline]
pub(crate) fn band(history: &mut [f64], gain: f64) -> f64 {
    const HEADROOM: f64 = 8.0;
    let tap = history[history.len() - 1];
    let peak = tap.abs() * gain.max(1.0);
    if peak <= HEADROOM {
        return tap * gain;
    }
    if !peak.is_finite() {
        history.fill(0.0);
        return 0.0;
    }
    let attenuation = HEADROOM / peak;
    for sample in &mut *history {
        *sample *= attenuation;
    }
    history[history.len() - 1] * gain
}
