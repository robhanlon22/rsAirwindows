//! Shared tape transport, emphasis, bias and magnetic response stages.

use crate::{biquad, clip, math, noise, stages::DampedIdle};

mod deck;
mod eq;
pub mod fatness;
pub mod tone;
mod transport;
pub use deck::{MonoDeck, MonoTrack, Recording, StereoDeck, Tracks};
pub use eq::{Emphasis, LogCurve, Tilt, log_highs};
pub use transport::{Flutter, LinkedFlutter, LinkedMotion, LinkedSettings, Motion, Transport};

/// Keep a tape master's clip ceiling after reconstructing the host signal.
/// The limiter, including its original one-tick lookahead when present,
/// still runs inside the transport with its own curve and dither seed.
pub type Master<T, const N: usize, const VERSION: u8> =
    crate::resample::Lookahead<T, N, Ceiling<VERSION>>;

#[derive(Debug, Default)]
pub struct Ceiling<const VERSION: u8>;

impl<const N: usize, const VERSION: u8> crate::resample::Direct<N> for Ceiling<VERSION> {
    fn direct(_: [f64; 2], _: &[f32; N]) -> [f64; 2] {
        [0.; 2]
    }
    fn finish(output: [f64; 2]) -> [f64; 2] {
        let limit = match VERSION {
            0 => 0.99,
            7 | 8 => 0.9549925859,
            9 => clip::SlewLimits::clip_only3(1).ceiling,
            _ => unreachable!(),
        };
        output.map(|x| x.clamp(-limit, limit))
    }
}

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
}

impl BiasHistory {
    fn decay(&mut self, gain: f64) {
        for sample in &mut self.previous {
            *sample = noise::flush_tiny(*sample * gain);
        }
        self.peak = noise::flush_tiny(self.peak * gain);
    }
}

impl Bias {
    #[inline]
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
            limit *= std::f64::consts::GOLDEN_RATIO;
        }
        Self {
            enabled: bias.abs() > 0.001,
            sticking,
            scale,
            limits,
        }
    }

    #[inline]
    fn process(&self, input: f64, history: &mut BiasHistory) -> f64 {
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
            // The limit is nonnegative. Clamping an upward step cannot
            // turn it into a downward step.
            let step = input - *previous;
            if step > limit {
                input = *previous + limit;
            } else if -step > limit {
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

/// The two staggered band-passes in DubSub2 and the tape heads.
/// Each processor owns its nonlinear drive, mix and bypass policy.
#[derive(Debug, Default)]
pub struct HeadFilters {
    first: biquad::Stereo,
    second: biquad::Stereo,
    center: f64,
}

impl HeadFilters {
    /// Update the two centers together. The main frequency is in cycles per sample.
    pub fn tune(&mut self, frequency: f64) {
        const RESONANCE: f64 = 0.6180339887498949;
        if self.center == frequency {
            return;
        }
        self.center = frequency;
        self.first.move_bandpass(frequency, RESONANCE);
        self.second.move_bandpass(frequency * 0.9375, RESONANCE);
    }

    #[inline]
    pub fn left(&mut self, sample: f64) -> f64 {
        self.second.left(self.first.left(sample))
    }

    #[inline]
    pub fn right(&mut self, sample: f64) -> f64 {
        self.second.right(self.first.right(sample))
    }
}

/// The head resonance is a nonlinear integrator feeding two detuned bandpasses.
#[derive(Debug, Default)]
pub struct HeadBump {
    idle: DampedIdle,
    left: f64,
    right: f64,
    filters: HeadFilters,
    drive: f64,
    damping: f64,
    mix: f64,
}

impl HeadBump {
    fn tune(&mut self, amount: f32, frequency: f64, scale: f64, frames: usize, quiet: [usize; 2]) {
        let resume = self.idle.advance(amount > 0.0, frames, quiet);
        for (ch, level) in [&mut self.left, &mut self.right].into_iter().enumerate() {
            if let Some(gain) = resume.gain(ch) {
                *level = noise::flush_tiny(*level * gain);
                self.filters.first.decay(ch, gain);
                self.filters.second.decay(ch, gain);
            }
        }
        self.drive = f64::from(amount) * 0.1 / scale;
        self.mix = f64::from(amount) * 0.5;
        self.damping = 0.0618 / scale.sqrt();
        self.filters.tune(frequency);
    }

    #[inline]
    pub fn left(&mut self, sample: f64) -> f64 {
        if self.mix == 0.0 {
            return 0.0;
        }
        self.left += sample * self.drive;
        self.left -= self.left * self.left * self.left * self.damping;
        self.filters.left(self.left) * self.mix
    }

    #[inline]
    pub fn right(&mut self, sample: f64) -> f64 {
        if self.mix == 0.0 {
            return 0.0;
        }
        self.right += sample * self.drive;
        self.right -= self.right * self.right * self.right * self.damping;
        self.filters.right(self.right) * self.mix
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
    #[inline]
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
    #[inline]
    pub fn saturate(&mut self, input: f64, settings: &Split) -> [f64; 2] {
        let Split { crossover, cutoff } = *settings;
        self.mid = noise::flush_tiny(self.mid * (1.0 - crossover) + input * crossover);
        let mut highs = input - self.mid;
        let mut lows = self.mid;
        // The sub estimate already releases as the cutoff approaches
        // either endpoint. A second bypass fade would make the final
        // floating-point step change the entire remaining tail.
        self.sub = low_pass(self.sub, lows, cutoff);
        lows -= self.sub;
        lows = clip::sine(lows);
        let angle = (highs.abs() * clip::SINE_LIMIT).min(clip::SINE_LIMIT);
        let loss = 1.0 - angle.cos();
        highs -= if highs < 0.0 { -loss } else { loss };
        [lows, highs]
    }
}

/// At the 96 kHz setting both console families cascade a
/// four-frame average and a two-frame average. Advance both on each tick.
#[derive(Debug, Default)]
pub(crate) struct Dark {
    history: [f64; 4],
    index: usize,
    last: f64,
}

impl Dark {
    #[inline]
    pub(crate) fn process(&mut self, x: f64) -> f64 {
        self.history[self.index] = x;
        self.index = (self.index + 1) & 3;
        let dark = self.history.iter().sum::<f64>() * 0.25;
        (dark + std::mem::replace(&mut self.last, dark)) * 0.5
    }
}

/// Slew-weighted averages surrounding a memoryless or moving-head stage.
#[derive(Debug, Default)]
pub struct TapeHack {
    before: Dark,
    after: Dark,
    previous: f64,
}

impl TapeHack {
    #[inline]
    pub fn process(&mut self, input: f64, scale: f64, head: impl FnOnce(f64) -> f64) -> f64 {
        let dark = self.before.process(input);
        let slew = ((self.previous - input).abs() * 0.12 * scale).min(1.);
        self.previous = dark;
        // The original extrapolates past the average on fast transients.
        let mix = 1. - (1. - slew - slew);
        let saturated = crate::clip::soft_saturate(head(input * (1. - mix) + dark * mix));
        saturated * (1. - mix) + self.after.process(saturated) * mix
    }
}

/// TapeHack2 and ToTape9 stack the averages in descending order.
/// At the highest supported rate, 192 kHz, the largest is eight frames.
#[derive(Debug, Default)]
struct DarkStack {
    eight: [f64; 8],
    four: [f64; 4],
    last: f64,
}

impl DarkStack {
    #[inline]
    fn process(&mut self, mut x: f64, scale: f64, index: usize) -> f64 {
        if scale >= 4. {
            self.eight[index] = x;
            x = self.eight.iter().sum::<f64>() * 0.125;
        }
        if scale >= 2. {
            self.four[index & 3] = x;
            x = self.four.iter().sum::<f64>() * 0.25;
        }
        (x + std::mem::replace(&mut self.last, x)) * 0.5
    }
}

/// Native tape compression. ToTape9 also calls the hysteresis stage.
#[derive(Debug, Default)]
pub struct Saturation {
    hysteresis: f64,
    previous: f64,
    scale: f64,
    index: usize,
    before: DarkStack,
    after: DarkStack,
}

impl Saturation {
    #[inline]
    pub fn hysteresis(&mut self, input: f64) -> f64 {
        let weight = (1.0 - input.abs()) * (1.0 - input.abs()) * 0.012;
        self.hysteresis = noise::flush_tiny(
            (self.hysteresis + input * input.abs()).clamp(-0.011449, 0.011449) * 0.999,
        );
        input + self.hysteresis * weight
    }

    /// Choose the averaging windows before processing this block.
    #[inline]
    pub fn prepare(&mut self, scale: f64) {
        if self.scale != scale {
            // A wider bank must not replay audio from its last visit.
            self.scale = scale;
            self.previous = 0.;
            self.index = 0;
            self.before = DarkStack::default();
            self.after = DarkStack::default();
        }
    }

    #[inline]
    pub fn saturate(&mut self, input: f64) -> f64 {
        let dark = self.before.process(input, self.scale, self.index);
        let slew = ((self.previous - input).abs() * 0.12 * self.scale).min(1.0);
        self.previous = dark;
        // Preserve the original subtraction order and the extrapolation above unity.
        let mix = 1.0 - (1.0 - slew - slew);
        let saturated = crate::clip::soft_saturate(input * (1.0 - mix) + dark * mix);
        let post = self.after.process(saturated, self.scale, self.index);
        self.index = (self.index + 1) & 7;
        saturated * (1.0 - mix) + post * mix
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
    bass: math::Lowpass,
    taper: f64,
    scale: f64,
    warp: f64,
}

impl OxideResponse {
    pub fn new(low: f64, high: f64, scale: f64) -> Self {
        Self {
            bass: math::Lowpass::new(low / 430., scale * 44100.),
            taper: 1.0 + high / 15.,
            scale: 5.0 / high,
            warp: (1. - scale) / (1. + scale),
        }
    }

    #[inline]
    pub fn highpass(&self, state: &mut f64, input: f64) -> f64 {
        input - self.bass.process(state, input)
    }

    /// The recording integrator has unity input gain. Moving its pole
    /// alone would also change the tape drive. Transform its delay before
    /// adding this sample to keep the 44.1 kHz gain at every rate.
    #[inline]
    pub fn record(&self, state: &mut f64, input: f64) -> f64 {
        let feedback = *state / self.taper;
        let output = feedback + input;
        if self.warp == 0. {
            *state = output;
            return output;
        }
        let delta = (output - *state) / (1. - self.warp / self.taper);
        let value = *state + delta;
        *state = value + self.warp * delta;
        value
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
            let driven = Self::saturate(response.highpass(bass, frame[i]) * gain);
            let recorded = response.record(&mut self.fast[bank][i], driven);
            Self::saturate(recorded / response.taper / response.scale)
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
    fn a_host_impulse_traverses_the_selected_tape_averages() {
        for (scale, numerators, denominator) in [
            (1., &[1., 1.][..], 2.),
            (2., &[1., 2., 2., 2., 1.], 8.),
            (4., &[1., 3., 5., 7., 8., 8., 8., 8., 7., 5., 3., 1.], 64.),
        ] {
            let mut stack = DarkStack::default();
            for i in 0..16 {
                let value = stack.process(if i == 0 { 1. } else { 0. }, scale, i & 7);
                assert_eq!(value * denominator, *numerators.get(i).unwrap_or(&0.));
            }
        }
    }

    #[test]
    fn standalone_bias_limits_even_at_neutral() {
        let mut history = BiasHistory::default();
        let neutral = Bias::new(0.5, 1.0);
        assert_eq!(neutral.apply(2.0, &mut history), 1.0);
        assert_eq!(neutral.apply(-2.0, &mut history), 0.975 - 1.0);
    }
}
