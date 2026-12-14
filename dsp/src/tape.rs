//! Shared tape transport, emphasis, bias and magnetic response stages.

use crate::{biquad, clip, noise};
use std::f64::consts::{PI, TAU};

/// Variable-delay read head. The mono processor uses just the current seed.
/// Stereo chooses between two speeds using the other channel's sweep.
#[derive(Debug)]
pub(crate) struct Transport {
    delay: Box<[f64]>,
    cursor: usize,
    phase: f64,
    speed: f64,
}

impl Transport {
    const LENGTH: usize = 1000;

    pub(crate) fn initialize(old: Option<&mut Self>) -> Self {
        Self {
            delay: crate::buffer(old.map(|s| &mut s.delay), 0.0, Self::LENGTH),
            cursor: 0,
            phase: PI,
            speed: 0.5,
        }
    }

    #[inline]
    fn read(&mut self, input: f64, flutter: &Flutter, next_speed: impl FnOnce() -> f64) -> f64 {
        if flutter.depth == 0.0 {
            return input;
        }
        self.delay[self.cursor] = input;
        let offset = flutter.depth + flutter.depth * self.phase.sin();
        self.phase += self.speed * flutter.frequency;
        if self.phase > TAU {
            self.phase -= TAU;
            self.speed = next_speed();
        }
        let first = (self.cursor + offset.floor() as usize) % Self::LENGTH;
        let second = (first + 1) % Self::LENGTH;
        let fraction = offset - offset.floor();
        self.cursor = if self.cursor == 0 {
            Self::LENGTH - 1
        } else {
            self.cursor - 1
        };
        self.delay[first] * (1.0 - fraction) + self.delay[second] * fraction
    }

    fn stereo_speed(&self, seed: &mut u32) -> f64 {
        let a = flutter_speed(*seed);
        noise::xorshift(seed);
        let b = flutter_speed(*seed);
        let target = (self.phase + self.speed).sin();
        if (a - target).abs() < (b - target).abs() {
            a
        } else {
            b
        }
    }
}

fn flutter_speed(seed: u32) -> f64 {
    0.24 + f64::from(seed) / noise::UINT_MAX * 0.74
}

pub(crate) struct Flutter {
    depth: f64,
    frequency: f64,
}

impl Flutter {
    pub(crate) fn new(depth: f32, speed: f32, scale: f64) -> Self {
        Self {
            depth: (f64::from(depth).powf(6.0) * scale * 50.0).min(498.0),
            frequency: 0.02 * f64::from(speed).powf(3.0) / scale,
        }
    }

    pub(crate) fn mono(&self, head: &mut Transport, input: f64, seed: u32) -> f64 {
        head.read(input, self, || flutter_speed(seed))
    }

    pub(crate) fn stereo(
        &self,
        [left, right]: &mut [Transport; 2],
        input: [f64; 2],
        noise: &mut noise::Stereo,
    ) -> [f64; 2] {
        // Right uses the already-advanced phase and speed of the left head.
        let l = left.read(input[0], self, || right.stereo_speed(&mut noise.left));
        let r = right.read(input[1], self, || left.stereo_speed(&mut noise.right));
        [l, r]
    }
}

/// Nine progressively tighter slew limits, with low-level sticking below
/// neutral bias. Bypassing the stage freezes its previous samples.
pub(crate) struct Bias {
    enabled: bool,
    sticking: f64,
    limits: [f64; 9],
}

#[derive(Debug, Default)]
pub(crate) struct BiasHistory([f64; 9]);

impl Bias {
    pub(crate) fn new(control: f32, scale: f64) -> Self {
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
            limits,
        }
    }

    #[inline]
    pub(crate) fn process(&self, input: f64, history: &mut BiasHistory) -> f64 {
        if !self.enabled {
            return input;
        }
        self.apply(input, history)
    }

    /// TapeBias keeps its slew history active through the neutral position.
    pub(crate) fn apply(&self, mut input: f64, history: &mut BiasHistory) -> f64 {
        for (previous, &limit) in history.0.iter_mut().zip(&self.limits) {
            if self.sticking > 0.0 {
                let held = *previous / 0.975;
                let mix = (input - held).abs() / self.sticking;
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
        }
        input
    }
}

/// The head resonance is a nonlinear integrator feeding two detuned bandpasses.
#[derive(Debug, Default)]
pub(crate) struct HeadBump {
    left: f64,
    right: f64,
    first: biquad::Stereo,
    second: biquad::Stereo,
    drive: f64,
    damping: f64,
    mix: f64,
}

impl HeadBump {
    pub(crate) fn tune(&mut self, amount: f32, frequency: f64, scale: f64) {
        self.drive = f64::from(amount) * 0.1 / scale;
        self.mix = f64::from(amount) * 0.5;
        self.damping = 0.0618 / scale.sqrt();
        const RESONANCE: f64 = 0.6180339887498949;
        self.first.tune_bandpass(frequency, RESONANCE);
        self.second.tune_bandpass(frequency * 0.9375, RESONANCE);
    }

    #[inline]
    pub(crate) fn left(&mut self, sample: f64) -> f64 {
        if self.mix == 0.0 {
            return 0.0;
        }
        self.left += sample * self.drive;
        self.left -= self.left * self.left * self.left * self.damping;
        self.second.left(self.first.left(self.left)) * self.mix
    }

    #[inline]
    pub(crate) fn right(&mut self, sample: f64) -> f64 {
        if self.mix == 0.0 {
            return 0.0;
        }
        self.right += sample * self.drive;
        self.right -= self.right * self.right * self.right * self.damping;
        self.second.right(self.first.right(self.right)) * self.mix
    }
}

/// ToTape7 and 8 split the signal before saturation. Only the low band
/// drives the head resonance.
#[derive(Debug, Default)]
pub(crate) struct SplitBand {
    mid: f64,
    sub: f64,
}

impl SplitBand {
    pub(crate) fn saturate(&mut self, input: f64, crossover: f64, cutoff: f64) -> [f64; 2] {
        self.mid = self.mid * (1.0 - crossover) + input * crossover;
        let mut highs = input - self.mid;
        let mut lows = self.mid;
        if cutoff > 0.0 {
            self.sub = self.sub * (1.0 - cutoff) + lows * cutoff;
            lows -= self.sub;
        }
        lows = clip::sine(lows);
        let angle = (highs.abs() * clip::SINE_LIMIT).min(clip::SINE_LIMIT);
        let loss = 1.0 - angle.cos();
        highs -= if highs < 0.0 { -loss } else { loss };
        [lows, highs]
    }
}

/// ToTape7 uses a static logarithmic curve on the isolated high band.
pub(crate) fn log_highs(input: f64, low: &mut f64, frequency: f64) -> f64 {
    *low = *low * (1.0 - frequency) + input * frequency;
    let high = (input - *low).clamp(-1.0, 1.0);
    log_magnitude(high.abs()).copysign(high)
}

fn log_magnitude(value: f64) -> f64 {
    (1.0 + 255.0 * value).ln() / 2.40823996531
}

/// Dubly3 and ToTape8–9 track the logarithmic gain separately on encode and decode.
#[derive(Debug)]
pub(crate) struct Emphasis {
    low: f64,
    previous: f64,
    gain: f64,
}

impl Default for Emphasis {
    fn default() -> Self {
        Self {
            low: 0.0,
            previous: 0.0,
            gain: 1.0,
        }
    }
}

impl Emphasis {
    pub(crate) fn encode(&mut self, input: f64, frequency: f64, amount: f64) -> f64 {
        self.process(input, frequency, amount, 2.848, 1.152)
    }

    pub(crate) fn decode(&mut self, input: f64, frequency: f64, amount: f64) -> f64 {
        self.process(input, frequency, amount, 2.628, 1.372)
    }

    fn process(
        &mut self,
        input: f64,
        frequency: f64,
        amount: f64,
        current_weight: f64,
        delayed_weight: f64,
    ) -> f64 {
        self.low = self.low * (1.0 - frequency) + input * frequency;
        let high = input - self.low;
        let weighted = (high * current_weight + self.previous).clamp(-1.0, 1.0);
        self.previous = high * delayed_weight;
        let mut gain = weighted.abs();
        if gain > 0.0 {
            let adjustment = log_magnitude(gain);
            if adjustment > 0.0 {
                gain /= adjustment;
            }
            self.gain = self.gain * (1.0 - frequency) + gain * frequency;
            input + weighted * self.gain * amount
        } else {
            input
        }
    }
}

/// TapeHack2 and ToTape9 darken fast transients both before and after the nonlinear curve.
#[derive(Debug, Default)]
pub(crate) struct Saturation {
    hysteresis: f64,
    previous: f64,
    position: usize,
    before: Averages,
    after: Averages,
}

impl Saturation {
    pub(crate) fn hysteresis(&mut self, input: f64) -> f64 {
        let weight = (1.0 - input.abs()) * (1.0 - input.abs()) * 0.012;
        self.hysteresis =
            (self.hysteresis + input * input.abs()).clamp(-0.011449, 0.011449) * 0.999;
        input + self.hysteresis * weight
    }

    pub(crate) fn saturate(&mut self, input: f64, scale: f64) -> f64 {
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
pub(crate) struct Fatness {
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
    pub(crate) fn process(&mut self, input: [f64; 2], balance: f64, depth: usize) -> [f64; 2] {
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
#[derive(Default)]
pub(crate) struct Oxide {
    bank: usize,
    bass: [[f64; 2]; 2],
    fast: [[f64; 2]; 2],
}

pub(crate) fn inches_per_second(speed: f32) -> f64 {
    let squared = speed * speed;
    (f64::from(squared * squared) * 148.5 + 1.5) * 1.1
}

pub(crate) struct OxideResponse {
    amount: f64,
    taper: f64,
    scale: f64,
}

impl OxideResponse {
    pub(crate) fn new(low: f64, high: f64, scale: f64) -> Self {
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
    fn saturate(sample: f64) -> f64 {
        let magnitude = clip::sine(sample.abs());
        if sample > 0.0 {
            magnitude
        } else {
            -magnitude
        }
    }

    pub(crate) fn process(
        &mut self,
        frame: [f64; 2],
        gain: f64,
        response: &OxideResponse,
    ) -> [f64; 2] {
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
        let saved = history.0;
        assert_eq!(Bias::new(0.5, 1.0).process(-0.75, &mut history), -0.75);
        assert_eq!(history.0, saved);
    }

    #[test]
    fn transport_interpolates_across_the_ring_and_reuses_storage_on_reset() {
        let mut head = Transport::initialize(None);
        let storage = head.delay.as_ptr();
        let flutter = Flutter {
            depth: 0.5,
            frequency: 0.0,
        };
        head.phase = 0.0;
        assert_eq!(flutter.mono(&mut head, 1.0, 0), 0.5);
        assert_eq!(flutter.mono(&mut head, 0.25, 0), 0.625);
        let reset = Transport::initialize(Some(&mut head));
        assert_eq!(reset.delay.as_ptr(), storage);
        assert_eq!(reset.cursor, 0);
        assert!(reset.delay.iter().all(|&x| x == 0.0));
    }

    #[test]
    fn only_the_head_that_wraps_draws_an_extra_random_value() {
        let mut heads = [Transport::initialize(None), Transport::initialize(None)];
        let mut noise = noise::Stereo::default();
        let mut next_left = noise.left;
        let right = noise.right;
        noise::xorshift(&mut next_left);
        heads[0].phase = TAU;
        Flutter::new(1.0, 1.0, 1.0).stereo(&mut heads, [0.0; 2], &mut noise);
        assert_eq!((noise.left, noise.right), (next_left, right));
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
