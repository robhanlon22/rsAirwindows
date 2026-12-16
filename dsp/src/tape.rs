//! Shared tape transport, emphasis, bias and magnetic response stages.

use crate::{biquad, clip, math, noise, stages::Idle};

mod deck;
mod eq;
pub mod tone;
mod transport;
pub use deck::{MonoDeck, Recording, StereoDeck};
pub use eq::{Emphasis, LogCurve, Tilt, log_highs};
pub use transport::{Flutter, LinkedFlutter, LinkedSettings, Transport};

/// Nine progressively tighter slew limits, with low-level sticking below
/// neutral bias. A short move through neutral preserves the slew history.
#[derive(Debug)]
pub struct Bias {
    enabled: bool,
    sticking: f64,
    scale: f64,
    limits: [f64; 9],
}

#[derive(Debug, Default)]
pub struct BiasHistory {
    previous: [f64; 9],
    peak: f64,
    idle: Idle,
}

impl Bias {
    pub fn new(control: f32, scale: f64) -> Self {
        let bias = f64::from(control) * 2.0 - 1.0;
        let sticking = if bias > 0.0 {
            0.0
        } else {
            bias.powf(4.0) * 0.25 / scale
        };
        let mut limit = if bias < 0.0 {
            1.0 / scale
        } else {
            (1.0 - bias).powf(3.0) / scale
        };
        let mut limits = [0.0; 9];
        for stage in limits.iter_mut().rev() {
            *stage = limit;
            limit *= 1.618033988749895;
        }
        Self {
            enabled: bias.abs() > 0.001,
            sticking,
            scale,
            limits,
        }
    }

    #[inline]
    pub fn process(&self, input: f64, history: &mut BiasHistory) -> f64 {
        if history.idle.resumed(self.enabled, 1) {
            *history = BiasHistory::default();
        }
        if !self.enabled {
            return input;
        }
        self.apply(input, history)
    }

    /// TapeBias keeps its slew history active through the neutral position.
    #[inline]
    pub fn apply(&self, mut input: f64, history: &mut BiasHistory) -> f64 {
        // Underbias reduces the blend as the difference shrinks. On
        // silence that leaves a DC tail decaying as 1/n in each stage.
        // Give new input a minimum weight only when the signal is quiet.
        let release = math::quiet_release(&mut history.peak, input, self.scale);
        for (previous, &limit) in history.previous.iter_mut().zip(&self.limits) {
            if self.sticking > 0.0 {
                let held = *previous / 0.975;
                let mix = (input - held).abs() / self.sticking;
                let mix = if release > 0.0 { mix.max(release) } else { mix };
                if mix < 1.0 {
                    input = input * mix + held * (1.0 - mix);
                }
            }
            if input - *previous > limit {
                input = *previous + limit;
            }
            if -(input - *previous) > limit {
                input = *previous - limit;
            }
            *previous = input * 0.975;
            if release > 0.0 {
                *previous = noise::flush_tiny(*previous);
            }
        }
        input
    }
}

/// The head resonance is a nonlinear integrator feeding two detuned bandpasses.
#[derive(Debug, Default)]
pub struct HeadBump {
    idle: Idle,
    left: f64,
    right: f64,
    first: biquad::Stereo,
    second: biquad::Stereo,
    drive: f64,
    damping: f64,
    mix: f64,
}

impl HeadBump {
    fn tune(&mut self, amount: f32, frequency: f64, scale: f64, frames: usize) {
        const RESONANCE: f64 = 0.6180339887498949;
        if self.idle.resumed(amount > 0.0, frames) {
            *self = Self::default();
        }
        self.drive = f64::from(amount) * 0.1 / scale;
        self.mix = f64::from(amount) * 0.5;
        self.damping = 0.0618 / scale.sqrt();
        self.first.tune_bandpass(frequency, RESONANCE);
        self.second.tune_bandpass(frequency * 0.9375, RESONANCE);
    }

    #[inline]
    pub fn left(&mut self, sample: f64) -> f64 {
        if self.mix == 0.0 {
            return 0.0;
        }
        self.left += sample * self.drive;
        self.left -= self.left * self.left * self.left * self.damping;
        self.second.left(self.first.left(self.left)) * self.mix
    }

    #[inline]
    pub fn right(&mut self, sample: f64) -> f64 {
        if self.mix == 0.0 {
            return 0.0;
        }
        self.right += sample * self.drive;
        self.right -= self.right * self.right * self.right * self.damping;
        self.second.right(self.first.right(self.right)) * self.mix
    }
}

// Zero drive removes even the input guard. A decaying pole can
// otherwise spend the rest of the session on a subnormal value.
#[inline]
fn low_pass(previous: f64, input: f64, amount: f64) -> f64 {
    noise::flush_tiny(math::one_pole(previous, input, amount))
}

#[derive(Debug)]
pub struct Split {
    crossover: f64,
    cutoff: f64,
}

impl Split {
    pub fn new(shape: f32, bump: f32, scale: f64) -> Self {
        Self {
            crossover: (f64::from(shape) * 0.618 + 0.382) / scale,
            cutoff: (f64::from(bump) * std::f64::consts::PI).sin() * 0.008 / scale,
        }
    }
}

/// ToTape7 and 8 split the signal before saturation. Only the low band
/// drives the head resonance.
#[derive(Debug, Default)]
pub struct SplitBand {
    mid: f64,
    sub: f64,
}

impl SplitBand {
    pub fn saturate(&mut self, input: f64, settings: &Split) -> [f64; 2] {
        let Split { crossover, cutoff } = *settings;
        self.mid = noise::flush_tiny(self.mid * (1.0 - crossover) + input * crossover);
        let mut highs = input - self.mid;
        let mut lows = self.mid;
        if cutoff > 0.0 {
            // At maximum HeadBmp, sin(π) leaves a tiny positive cutoff
            // whose complement rounds to one. Release the old low band.
            self.sub = low_pass(self.sub, lows, cutoff);
            lows -= self.sub;
        } else {
            self.sub = math::release(self.sub);
        }
        lows = clip::sine(lows);
        let angle = (highs.abs() * clip::SINE_LIMIT).min(clip::SINE_LIMIT);
        let loss = 1.0 - angle.cos();
        highs -= if highs < 0.0 { -loss } else { loss };
        [lows, highs]
    }
}

/// TapeHack2 and ToTape9 darken fast transients both before and after the nonlinear curve.
#[derive(Debug, Default)]
pub struct Saturation {
    hysteresis: f64,
    previous: f64,
    position: usize,
    before: Averages,
    after: Averages,
}

impl Saturation {
    pub fn hysteresis(&mut self, input: f64) -> f64 {
        let weight = (1.0 - input.abs()) * (1.0 - input.abs()) * 0.012;
        self.hysteresis = noise::flush_tiny(
            (self.hysteresis + input * input.abs()).clamp(-0.011449, 0.011449) * 0.999,
        );
        input + self.hysteresis * weight
    }

    pub fn saturate(&mut self, input: f64, scale: f64) -> f64 {
        let window = ((scale * 2.0) as usize).clamp(2, 32);
        let dark = self.before.smooth(input, window, self.position);
        let slew = ((self.previous - input).abs() * 0.12 * scale).min(1.0);
        // Preserve the original subtraction order and the extrapolation above unity.
        let mix = 1.0 - (1.0 - slew - slew);
        self.previous = dark;
        let saturated = crate::clip::soft_saturate(input * (1.0 - mix) + dark * mix);
        let post = self.after.smooth(saturated, window, self.position);
        self.position = (self.position + 1) % 32;
        saturated * (1.0 - mix) + post * mix
    }
}

#[derive(Debug, Default)]
struct Averages {
    samples_32: [f64; 32],
    samples_16: [f64; 16],
    samples_8: [f64; 8],
    samples_4: [f64; 4],
    samples_2: [f64; 2],
}

impl Averages {
    fn smooth(&mut self, mut input: f64, window: usize, position: usize) -> f64 {
        if window >= 32 {
            input = average(&mut self.samples_32, position, input);
        }
        if window >= 16 {
            input = average(&mut self.samples_16, position, input);
        }
        if window >= 8 {
            input = average(&mut self.samples_8, position, input);
        }
        if window >= 4 {
            input = average(&mut self.samples_4, position, input);
        }
        average(&mut self.samples_2, position, input)
    }
}

#[inline]
fn average<const N: usize>(history: &mut [f64; N], position: usize, sample: f64) -> f64 {
    history[position % N] = sample;
    // Always sum from slot zero. A running sum would drift over time.
    history.iter().copied().fold(0.0, |sum, x| sum + x) / N as f64
}

/// TapeFat and TapeDelay sum the current sample and the selected sparse taps
/// in wrapping 24-bit fixed point, then divide by the number of delayed taps.
#[derive(Debug)]
pub struct Fatness {
    cursor: usize,
    history: [[i32; 2]; 128],
}

impl Default for Fatness {
    fn default() -> Self {
        Self {
            cursor: 0,
            history: [[0; 2]; 128],
        }
    }
}

impl Fatness {
    pub fn process(&mut self, input: [f64; 2], balance: f64, depth: usize) -> [f64; 2] {
        const TAPS: [usize; 32] = [
            1, 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79,
            83, 89, 97, 101, 103, 107, 109, 113, 127,
        ];
        const SCALE: f64 = 8388608.0;
        let mut sum = input.map(|x| (x * SCALE) as i32);
        let history = &mut self.history;
        history[self.cursor % 128] = sum;
        for &offset in &TAPS[..depth] {
            let pair = history[(self.cursor + offset) % 128];
            sum = std::array::from_fn(|i| sum[i].wrapping_add(pair[i]));
        }
        self.cursor = if self.cursor == 0 {
            128
        } else {
            self.cursor - 1
        };
        let wet = balance.abs();
        std::array::from_fn(|i| {
            let tone = f64::from(sum[i] / depth as i32 + 1) / SCALE * wet;
            if balance < 0.0 {
                input[i] - tone
            } else {
                input[i] * (1.0 - wet) + tone
            }
        })
    }
}

/// The original IronOxide5 and Classic write only delay slots 0 and 131.
/// The slow path reads 4..=130 and therefore stays silent. Keep that response
/// without allocating two untouched delay buffers.
#[derive(Debug, Default)]
pub struct Oxide {
    bank: usize,
    bass: [[f64; 2]; 2],
    fast: [[f64; 2]; 2],
}

pub fn inches_per_second(speed: f32) -> f64 {
    let squared = speed * speed;
    (f64::from(squared * squared) * 148.5 + 1.5) * 1.1
}

#[derive(Debug)]
pub struct OxideResponse {
    amount: f64,
    taper: f64,
    scale: f64,
}

impl OxideResponse {
    pub fn new(low: f64, high: f64, scale: f64) -> Self {
        Self {
            amount: low / 430.0 / scale,
            taper: 1.0 + (high / 15.0) / scale,
            scale: 5.0 / high * scale,
        }
    }
}

impl Oxide {
    // The original rectifier reapplies the sign after saturation. Both
    // zeros take the negative branch, including a fully decayed tail.
    pub fn saturate(sample: f64) -> f64 {
        let magnitude = clip::sine(sample.abs());
        if sample > 0.0 { magnitude } else { -magnitude }
    }

    pub fn process(&mut self, frame: [f64; 2], gain: f64, response: &OxideResponse) -> [f64; 2] {
        let bank = self.bank;
        self.bank ^= 1;
        std::array::from_fn(|i| {
            let bass = &mut self.bass[bank][i];
            *bass = *bass * (1.0 - response.amount) + frame[i] * response.amount;
            let driven = Self::saturate((frame[i] - *bass) * gain);
            let fast = &mut self.fast[bank][i];
            *fast = *fast / response.taper + driven;
            Self::saturate(*fast / response.taper / response.scale)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oxide_keeps_the_rectifier_sign_at_silence() {
        let response = OxideResponse::new(15.0, 15.0, 1.0);
        let frame = Oxide::default().process([0.0, -0.0], 1.0, &response);
        assert_eq!(frame.map(f64::to_bits), [(-0.0_f64).to_bits(); 2]);
    }

    #[test]
    fn neutral_bias_bypasses_without_changing_slew_history() {
        let mut history = BiasHistory::default();
        let over = Bias::new(0.75, 1.0);
        assert_eq!(over.process(1.0, &mut history), 0.125);
        let saved = history.previous;
        assert_eq!(Bias::new(0.5, 1.0).process(-0.75, &mut history), -0.75);
        assert_eq!(history.previous, saved);
    }

    #[test]
    fn silent_underbias_settles_without_losing_quiet_input() {
        let bias = Bias::new(0.0, 1.0);
        let mut history = BiasHistory::default();
        for _ in 0..4096 {
            bias.apply(0.5, &mut history);
        }
        let mut last = 0.0;
        for _ in 0..65_536 {
            last = bias.apply(1e-5, &mut history);
        }
        assert!((last - 1e-5).abs() < 1e-12);
        for _ in 0..131_072 {
            bias.apply(0.0, &mut history);
        }
        assert_eq!(history.previous, [0.0; 9]);
    }

    #[test]
    fn zero_drive_lets_the_split_and_hysteresis_settle() {
        let mut bands = SplitBand::default();
        let split = Split::new(0.5, 0.5, 1.0);
        let mut wide = Saturation::default();
        bands.saturate(0.7, &split);
        wide.hysteresis(0.7);
        for _ in 0..800_000 {
            bands.saturate(0.0, &split);
            wide.hysteresis(0.0);
        }
        assert_eq!([bands.mid, bands.sub, wide.hysteresis], [0.0; 3]);
    }

    #[test]
    fn enabled_averages_cascade_from_largest_to_smallest() {
        let mut averages = Averages::default();
        assert_eq!(averages.smooth(1.0, 4, 0), 0.125);
        assert_eq!(averages.smooth(0.0, 4, 1), 0.25);
        assert_eq!(averages.smooth(0.0, 2, 2), 0.125);
    }

    #[test]
    fn standalone_bias_limits_even_at_neutral() {
        let mut history = BiasHistory::default();
        let neutral = Bias::new(0.5, 1.0);
        assert_eq!(neutral.apply(2.0, &mut history), 1.0);
        assert_eq!(neutral.apply(-2.0, &mut history), 0.975 - 1.0);
    }

    #[test]
    fn sparse_taps_keep_the_original_mirrored_write_at_wrap() {
        let mut filter = Fatness::default();
        let lsb = 1.0 / 8388608.0;
        let impulse = [0.75, 0.0];
        assert_eq!(filter.process(impulse, 1.0, 3), [0.25 + lsb, lsb]);
        // Cursor 128 immediately overwrites the mirrored slot zero.
        assert_eq!(filter.process([0.0; 2], 1.0, 3), [lsb; 2]);
        assert_eq!(filter.process(impulse, 1.0, 3), [0.25 + lsb, lsb]);
        for _ in 0..3 {
            assert_eq!(filter.process([0.0; 2], 1.0, 3), [0.25 + lsb, lsb]);
        }
        assert_eq!(filter.process([0.0; 2], 1.0, 3), [lsb; 2]);
    }
}
