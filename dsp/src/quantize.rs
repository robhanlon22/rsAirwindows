//! Shared quantization steps, noise shaping and rounding decisions.
use crate::{noise, Kernel, Precision};

pub(crate) const CD: f64 = 32768.0;
pub(crate) const HD: f64 = 8388608.0;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Scale {
    pub(crate) input: f64,
    pub(crate) output: f64,
}

impl Scale {
    // The controls and the final multiplier are rounded to float in both paths.
    pub(crate) fn new(resolution: f32, derez: f32) -> Self {
        let base = if noise::RESOLUTIONS.index(resolution) == 1 {
            HD
        } else {
            CD
        };
        let input = f64::from(((base * (1.0 - f64::from(derez)).powf(6.0)) as f32).max(0.0001));
        Self {
            input,
            output: input.max(8.0),
        }
    }
}

pub(crate) fn depth(rate: f64) -> usize {
    ((17.0 * crate::math::scale(rate)) as usize).clamp(3, 98)
}

pub(crate) trait Rounding: Default + Send {
    const CLIP: bool = false;
    const ADVANCE_MONITOR_SEEDS: bool = true;
    fn output(&mut self, x: f64, scale: Scale, depth: usize) -> f64 {
        let rounded = self.round(x * scale.input, depth) / scale.output;
        if Self::CLIP {
            rounded.clamp(-1.0, 1.0)
        } else {
            rounded
        }
    }
    fn round(&mut self, scaled: f64, depth: usize) -> f64;
}

#[derive(Default)]
pub(crate) struct Quantized<R> {
    channels: [R; 2],
    noise: noise::Stereo,
}

impl<R: Rounding> Kernel<2> for Quantized<R> {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = Scale::new(params[0], params[1]);
        let depth = depth(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            self.noise.advance();
            *l = self.channels[0].output(a, scale, depth);
            *r = self.channels[1].output(b, scale, depth);
        }
    }
}

impl Rounding for Benford {
    const CLIP: bool = true;
    // Only the first Monitoring keeps its denormal seeds fixed.
    const ADVANCE_MONITOR_SEEDS: bool = false;
    fn round(&mut self, input: f64, _: usize) -> f64 {
        self.quantize(input)
    }
}

// Monitoring2 and Dark use single precision for both storage and slope
// accumulation. Monitoring3 and Mastering have double precision histories.
#[derive(Debug)]
pub(crate) struct Dark32([f32; 100]);

impl Default for Dark32 {
    fn default() -> Self {
        Self([0.0; 100])
    }
}

impl Rounding for Dark32 {
    fn round(&mut self, input: f64, depth: usize) -> f64 {
        let mut slew = 0.0_f32;
        for pair in self.0[..=depth].windows(2) {
            slew += pair[1] - pair[0];
        }
        slew /= depth as f32;
        let distance = |candidate: i32| (self.0[0] - candidate as f32 - slew).abs();
        let lower = input.floor() as i32;
        let upper = (input + 1.0).floor() as i32;
        let choice = if distance(lower) < distance(upper) {
            lower
        } else {
            upper
        };
        self.0.copy_within(..=depth, 1);
        self.0[0] = choice as f32;
        f64::from(choice)
    }
}

#[derive(Default)]
pub(crate) struct ShapedDark {
    history: Dark,
    feedback: TenNines,
}

impl Rounding for ShapedDark {
    fn round(&mut self, input: f64, depth: usize) -> f64 {
        let shaped = input + self.feedback.correction();
        let selected = self.history.quantize(shaped, depth);
        self.feedback.feed_back(shaped, selected);
        selected
    }
}
// Dark chooses the integer step whose slope best matches recent history.
// The sum and distance tests round to f32 even in the double-precision path.
#[derive(Debug)]
pub(crate) struct Dark {
    history: [f64; 100],
}

impl Default for Dark {
    fn default() -> Self {
        Self {
            history: [0.0; 100],
        }
    }
}

impl Dark {
    pub(crate) fn quantize(&mut self, input: f64, depth: usize) -> f64 {
        let mut slew = 0.0_f32;
        for pair in self.history[..=depth].windows(2) {
            slew = (f64::from(slew) + (pair[1] - pair[0])) as f32;
        }
        slew /= depth as f32;
        let distance =
            |candidate: f64| (self.history[0] - candidate - f64::from(slew)).abs() as f32;
        let lower = f64::from(input.floor() as i32);
        let upper = f64::from((input + 1.0).floor() as i32);
        let selected = if distance(lower) < distance(upper) {
            lower
        } else {
            upper
        };
        self.history.copy_within(..=depth, 1);
        self.history[0] = selected;
        selected
    }
}

// Ten Nines alternates the sign of the previous error in two leaky integrators.
#[derive(Debug, Default)]
pub(crate) struct TenNines {
    odd: f64,
    even: f64,
    previous: f64,
    even_phase: bool,
}

impl TenNines {
    const DECAY: f64 = 0.9999999999;

    pub(crate) fn correction(&mut self) -> f64 {
        let (active, other) = if self.even_phase {
            (&mut self.even, &mut self.odd)
        } else {
            (&mut self.odd, &mut self.even)
        };
        *active = *active * Self::DECAY + self.previous;
        *other = *other * Self::DECAY - self.previous;
        self.even_phase = !self.even_phase;
        *active
    }

    pub(crate) fn feed_back(&mut self, shaped: f64, quantized: f64) {
        self.previous = (shaped.floor() - quantized) * Self::DECAY;
    }
}

#[derive(Debug)]
pub(crate) struct Benford {
    bins: [f64; 11],
    pub(crate) shaping: f64,
}

impl Default for Benford {
    fn default() -> Self {
        Self {
            bins: Self::TARGET,
            shaping: 0.0,
        }
    }
}

impl Benford {
    const TARGET: [f64; 11] = [
        1000.0, 301.0, 176.0, 125.0, 97.0, 79.0, 67.0, 58.0, 51.0, 46.0, 1000.0,
    ];

    pub(crate) fn quantize(&mut self, dry: f64) -> f64 {
        let shaped = dry - self.shaping;
        let mut decay = false;
        let (lower, lower_score) = self.score(shaped.floor(), &mut decay);
        let (upper, upper_score) = self.score(shaped.ceil(), &mut decay);
        // The original tests ceil but emits the next integer even on an exact tie.
        let (bin, output) = if lower_score < upper_score {
            (lower, shaped.floor())
        } else {
            (upper, (shaped + 1.0).floor())
        };
        self.bins[bin] += 1.0;
        if decay {
            for count in &mut self.bins[1..] {
                *count *= 0.99;
            }
        }
        self.shaping = (self.shaping + (output - dry)).clamp(-shaped.abs(), shaped.abs());
        output
    }

    // The earlier CD and Naturalize algorithms round up with ceil, including
    // on exact integers. Only their unscored catch-all bin decays.
    pub(crate) fn round_legacy(&mut self, x: f64) -> f64 {
        let mut ignored = false;
        let (a, lower) = self.score(x.floor(), &mut ignored);
        let (b, upper) = self.score(x.ceil(), &mut ignored);
        let (bin, result) = if lower < upper {
            (a, x.floor())
        } else {
            (b, x.ceil())
        };
        self.bins[bin] += 1.0;
        self.bins[10] /= 2.0;
        result
    }
    pub(crate) fn shape_legacy(&mut self, x: f64, dry: f64, scale: f64) -> f64 {
        let output = self.round_legacy((x - self.shaping) * scale) / scale;
        self.shaping += output - dry;
        output
    }

    fn score(&mut self, mut candidate: f64, decay: &mut bool) -> (usize, f64) {
        while candidate.is_finite() && candidate >= 1.0 {
            candidate /= 10.0;
        }
        while candidate < 1.0 && candidate > 1e-7 {
            candidate *= 10.0;
        }
        let digit = candidate.floor() as usize;
        // Zero and negative candidates use the unscored catch-all bin.
        if !(1..=9).contains(&digit) {
            return (10, 0.0);
        }
        self.bins[digit] += 1.0;
        *decay |= self.bins[digit] > 982.0;
        let mut score = 0.0;
        for (target, count) in Self::TARGET[1..=9].iter().zip(&self.bins[1..=9]) {
            score += target - count;
        }
        self.bins[digit] -= 1.0;
        (digit, score)
    }
}
