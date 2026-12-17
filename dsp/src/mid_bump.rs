//! Three resonators shared by MidBump and ConsoleR. ConsoleR interpolates
//! the same targets before passing them to the equalizer.

use crate::{biquad::TransposedState, filters::Feedback};

/// Return the last smoothing tap at the current gain. A rapid frequency or Q
/// change can amplify energy left by the old tuning by five orders of magnitude.
/// When a band exceeds 18 dB of headroom, attenuate the entire resonator
/// together so it releases naturally. Leave the dry signal and other bands alone.
#[inline]
pub fn band(history: &mut [f64], gain: f64) -> f64 {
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

#[derive(Debug, Clone)]
pub(crate) struct Tuning {
    pub(crate) gain: f64,
    pub(crate) frequency: f64,
    pub(crate) q: f64,
}

fn tune_band(level: f64, frequency: f64, width: f64, base: f64, slope: f64) -> Tuning {
    let q = base - width * (level * 0.125 + 0.875) * slope;
    let gain = (level.powf(3.0) / frequency / q).sqrt();
    Tuning { gain, frequency, q }
}

/// The treble step and oversampling decision must use the same rate.
#[derive(Debug, Clone)]
pub struct Settings {
    pub(crate) bands: [Tuning; 3],
    pub(crate) oversample: bool,
}

pub fn tune(scale: f64, controls: [f64; 9]) -> Settings {
    let [high, high_f, high_q, mid, mid_f, mid_q, low, low_f, low_q] = controls;
    let oversample = scale < 1.2;
    let mut treble = tune_band(high, (high_f + 0.618).powf(2.0) / scale, high_q, 0.51, 0.5);
    if oversample {
        // Compute the gain at the original rate before halving the step.
        treble.frequency *= 0.5;
    }
    let middle = tune_band(
        mid,
        (mid_f + 0.1).powf(3.0) * 0.07 / scale,
        mid_q,
        0.251,
        0.25,
    );
    let bass = tune_band(
        low,
        (low_f + 0.25).powf(4.0) * 0.00015 / scale,
        low_q,
        0.1251,
        0.125,
    );

    Settings {
        bands: [treble, middle, bass],
        oversample,
    }
}

#[derive(Debug, Default)]
pub struct Equalizer {
    high: [f64; 5],
    mid: [f64; 6],
    low: [f64; 7],
    previous: f64,
}

fn resonate(history: &mut [f64], tuning: &Tuning, excitation: f64) {
    history[0] += tuning.frequency * history[1];
    history[1] = tuning.frequency * excitation - history[0] - tuning.q * history[1] + history[1];
}

fn smooth(history: &mut [f64]) {
    for i in 2..history.len() {
        history[i] = 0.5 * history[i] + history[i - 1];
    }
}

impl Tuning {
    /// On silence o' = -(n + o) - (f + q - 2) o and
    /// -(n' + o') = -(1 - q) o. These are the two biquad residuals.
    fn poles(&self) -> [f64; 2] {
        [self.frequency + self.q - 2., 1. - self.q]
    }

    #[inline]
    pub(crate) fn retune<const N: usize>(
        &self,
        old: &Self,
        band: usize,
        channels: [&mut Equalizer; N],
    ) {
        if self.frequency == old.frequency && self.q == old.q {
            return;
        }
        let mut memories = channels.map(|eq| match band {
            0 => &mut eq.high[..],
            1 => &mut eq.mid[..],
            _ => &mut eq.low[..],
        });
        let mut states = memories.each_ref().map(|h| TransposedState {
            z1: h[1],
            z2: -(h[0] + h[1]),
        });
        Feedback::transfer(old.poles(), self.poles(), &mut states);
        // Output includes 1 / sqrt(f q). A rise in that gain would also
        // amplify the smoothing taps. Keep the level knob independent.
        let before = old.frequency * old.q;
        let after = self.frequency * self.q;
        let scale = if after < before {
            (after / before).sqrt()
        } else {
            1.
        };
        for (h, z) in memories.iter_mut().zip(states) {
            h[1] = z.z1;
            h[0] = -z.z2 - z.z1;
            if scale < 1. {
                for sample in h.iter_mut() {
                    *sample *= scale;
                }
            }
        }
    }
}

impl Settings {
    /// Call once per actual tuning change, before either oversampling step.
    pub fn retune(&self, previous: &Self, channels: &mut [Equalizer; 2]) {
        for (i, (old, new)) in previous.bands.iter().zip(&self.bands).enumerate() {
            new.retune(old, i, channels.each_mut());
        }
    }
}

impl Equalizer {
    pub fn process(&mut self, x: f64, settings: &Settings) -> f64 {
        let [high, mid, low] = &settings.bands;
        if settings.oversample {
            resonate(&mut self.high, high, high.q * (self.previous + x) * 0.5);
            smooth(&mut self.high);
            self.previous = x;
        }
        // The original pad divides by min(1 + the three nonnegative gains, 1).
        let mut output = x;
        for (history, settings) in [
            (&mut self.high[..], high),
            (&mut self.mid[..], mid),
            (&mut self.low[..], low),
        ] {
            resonate(history, settings, settings.q * x);
            smooth(history);
            output += band(history, settings.gain);
        }
        output
    }
}
