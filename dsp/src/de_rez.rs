//! Shared sample clocks, interpolation and quantization for the DeRez family.

use crate::stages::Idle;
use std::array;

/// The two capture modes use the same scale. The biased mode adds
/// half a step *after* scaling, so its offset also depends on the bit depth.
#[derive(Debug, Clone, Copy)]
pub struct Quantizer {
    scale: f64,
    bias: f64,
}

impl Quantizer {
    #[inline]
    pub fn new(bits: f64) -> Self {
        Self {
            scale: 2.0_f64.powf(bits),
            bias: 0.0,
        }
    }

    #[inline]
    pub fn biased(bits: f64) -> Self {
        let mut q = Self::new(bits);
        q.bias = 0.5 / q.scale;
        q
    }

    #[inline]
    pub fn quantize(self, x: f64) -> f64 {
        (x * self.scale + self.bias).floor() / self.scale
    }
}

/// DeRez3 and DeBez each interpolate three captured points, then
/// scale the sum differently. New samples enter at index zero.
#[inline]
pub fn quadratic_sum([newest, middle, oldest]: [f64; 3], phase: f64) -> f64 {
    let early = oldest * (1.0 - phase) + middle * phase;
    let late = middle * (1.0 - phase) + newest * phase;
    middle + early * (1.0 - phase) + late * phase
}

#[derive(Debug)]
pub struct Settings {
    rate: f64,
    step: f64,
    soften: f64,
}

impl Settings {
    pub fn new(rate: f32, resolution: f32, sample_rate: f64) -> Self {
        let rate = (f64::from(rate).powf(3.0) + 0.0005).min(1.0);
        Self {
            rate: rate / crate::math::scale(sample_rate),
            step: (1.0 - f64::from(resolution)).powf(3.0) / 3.0,
            soften: (1.0 + rate) / 2.0,
        }
    }
}

#[derive(Debug, Default)]
pub struct Reducer {
    previous_input: [f64; 2],
    held: [f64; 2],
    position: f64,
    rate: f64,
    step: f64,
}

impl Reducer {
    pub fn previous_input(&self) -> [f64; 2] {
        self.previous_input
    }

    pub fn sample_and_hold(&mut self, input: [f64; 2], target: &Settings) -> [f64; 2] {
        self.rate = (self.rate * 999.0 + target.rate) / 1000.0;
        self.step = (self.step * 999.0 + target.step) / 1000.0;
        // At full resolution the smoother can settle on a subnormal
        // indefinitely. Quantization is already bypassed below 0.0005.
        if self.step < f64::MIN_POSITIVE {
            self.step = 0.0;
        }
        self.position += self.rate;
        let previous = std::mem::replace(&mut self.previous_input, input);
        if self.position <= 1.0 {
            return self.held;
        }

        // Interpolate across the clock crossing and soften only that frame.
        self.position -= 1.0;
        let held = self.held;
        self.held =
            array::from_fn(|ch| previous[ch] * self.position + input[ch] * (1.0 - self.position));
        array::from_fn(|ch| held[ch] * (1.0 - target.soften) + self.held[ch] * target.soften)
    }

    pub fn quantize(&self, frame: [f64; 2]) -> [f64; 2] {
        if self.step <= 0.0005 {
            return frame;
        }
        frame.map(|x| round_away(x, self.step) * (1.0 - self.step))
    }
}

pub fn round_away(sample: f64, step: f64) -> f64 {
    // Keep the original subtraction rounding through at least ±2.048 at
    // every active DeRez resolution, including on overloaded signals.
    round_away_with_limit::<4096>(sample, step)
}

pub fn round_away_with_limit<const MAX_BINS: u32>(sample: f64, step: f64) -> f64 {
    const EXPONENT: u64 = 0x7ff << 52;
    let magnitude = sample.abs();
    // At extreme levels a direct subtraction can round back to its input.
    let mut offset = if magnitude > step * f64::from(MAX_BINS) {
        magnitude % step
    } else {
        magnitude
    };

    // Within one exponent the spacing of f64 values is constant. Take
    // one real step first (a halfway result rounds to an even mantissa),
    // then skip equal rounded steps down to the next power of two. Never
    // skip across it, since the rounding changes there.
    for _ in 0..MAX_BINS.ilog2() {
        if offset <= 32.0 * step {
            break;
        }
        offset -= step;
        let boundary = f64::from_bits(offset.to_bits() & EXPONENT);
        let stride = offset - (offset - step);
        // Leave the last stride to a real subtraction. Rounding at the
        // boundary itself can land one representable value below it.
        let count = (((offset - boundary) / stride).ceil() - 1.0).max(0.0);
        offset -= count * stride;
    }
    // Direct subtraction is cheaper for the last few steps. Preserve an
    // extra step when rounding leaves a tiny positive residual.
    for _ in 0..=MAX_BINS {
        if offset <= 0.0 {
            break;
        }
        offset -= step;
    }
    (magnitude - offset).copysign(sample)
}

// DeRez4 and DeRez5 bracket their interpolators with two independent
// quadratic filter stages. Bright halves the input only on the first pass.
#[derive(Debug)]
pub struct Clock {
    pub step: f64,
    pub trim: f64,
}
impl Clock {
    fn from_period(period: f64) -> Self {
        let step = 0.99999999 / period;
        Self {
            step,
            trim: 1.0 - step * (period / (period + 1.0)),
        }
    }
    pub fn new(rate: f64) -> Self {
        if rate == 0.0 {
            return Self {
                step: 0.0,
                trim: 1.0,
            };
        }
        Self::from_period(if rate > 1e-6 {
            (1.0 / rate).trunc()
        } else {
            999999.0
        })
    }
}

#[derive(Debug)]
pub struct Tone {
    bright: Option<Clock>,
    bass: Clock,
}
impl Tone {
    pub fn new(bright: f32, bass: f32, scale: f64) -> Self {
        let period = (1.0 - f64::from(bright).powf(2.0)) * 4.0 * scale;
        let bright = (period > 1.0).then(|| Clock::from_period(period.trunc()));
        let bass = Clock::new(f64::from(bass).powf(4.0) * 0.25 / scale);
        Self { bright, bass }
    }
}

#[derive(Debug, Default)]
struct Quadratic {
    phase: f64,
    sum: f64,
    a: f64,
    b: f64,
    c: f64,
}
impl Quadratic {
    fn filter(&mut self, input: f64, clock: &Clock) -> (f64, f64) {
        self.phase += clock.step;
        self.sum += input * clock.step;
        if self.phase > clock.trim {
            self.c = self.b;
            self.b = self.a;
            self.a = self.sum * (0.5 - clock.step * 0.082);
            self.sum = 0.0;
            self.phase = 0.0;
        }
        let x = self.phase;
        (
            self.b + self.c * (1.0 - x) * (1.0 - x),
            self.b * 2.0 * (1.0 - x) * x + self.a * x * x,
        )
    }
}

#[derive(Debug, Default)]
struct Filter {
    bright: Quadratic,
    bass: Quadratic,
}
impl Filter {
    fn process(&mut self, mut x: f64, settings: &Tone, drive: f64) -> f64 {
        if let Some(bright) = &settings.bright {
            let (a, b) = self.bright.filter(x * drive, bright);
            x = (a + b) / bright.trim;
        }
        if settings.bass.step > 0.0 {
            let (a, b) = self.bass.filter(x, &settings.bass);
            x = (x - a * 0.5 - b * 0.5) / settings.bass.trim;
        }
        x
    }
}

/// DeRez4 and DeRez5 have one set of bypass controls but independent
/// samples and interpolation phases for each channel.
#[derive(Debug, Default)]
pub struct Stereo {
    pre: [Filter; 2],
    post: [Filter; 2],
    points: [Interpolator; 2],
    bright_idle: Idle,
    bass_idle: Idle,
    reducer_idle: Idle,
}

impl Stereo {
    /// A slow active clock may hold a sample longer than the timeout.
    /// Return true only when the reducer resumes after a long bypass.
    pub fn prepare(&mut self, tone: &Tone, reducing: bool, frames: usize) -> bool {
        if self
            .bright_idle
            .expired_on_resume(tone.bright.is_some(), frames)
        {
            for filter in self.pre.iter_mut().chain(&mut self.post) {
                filter.bright = Quadratic::default();
            }
        }
        if self
            .bass_idle
            .expired_on_resume(tone.bass.step > 0., frames)
        {
            for filter in self.pre.iter_mut().chain(&mut self.post) {
                filter.bass = Quadratic::default();
            }
        }
        let restart = self.reducer_idle.expired_on_resume(reducing, frames);
        if restart {
            self.points = Default::default();
        }
        restart
    }

    /// The two models use different clocks between the same filters.
    #[inline]
    pub fn process(
        &mut self,
        input: [f64; 2],
        tone: &Tone,
        mut reduce: impl FnMut(usize, &mut Interpolator, f64) -> f64,
    ) -> [f64; 2] {
        array::from_fn(|ch| {
            let x = self.pre[ch].process(input[ch], tone, 0.5);
            let reduced = reduce(ch, &mut self.points[ch], x);
            self.post[ch].process(reduced, tone, 1.)
        })
    }
}

#[derive(Debug, Default)]
pub struct Interpolator {
    phase: f64,
    previous: f64,
    current: f64,
}

impl Interpolator {
    pub fn advance(&mut self, x: f64, step: f64) -> bool {
        self.phase += step;
        if self.phase <= 0.9999999 {
            return false;
        }
        self.previous = self.current;
        self.current = x;
        self.phase = 0.0;
        true
    }
    pub fn interpolate(&self, width: f64) -> f64 {
        self.previous + (self.current - self.previous) * (self.phase * width)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_half_step_bias_is_applied_after_scaling() {
        let plain = Quantizer::new(1.);
        let biased = Quantizer::biased(1.);
        assert_eq!(plain.quantize(0.375), 0.);
        assert_eq!(biased.quantize(0.375), 0.5);
        assert_eq!(biased.quantize(0.25), 0.);
        assert_eq!(plain.quantize(-0.125), -0.5);
        assert_eq!(biased.quantize(-0.125), 0.);
    }

    #[test]
    fn full_resolution_clears_the_decaying_step_before_it_stays_subnormal() {
        let mut reducer = Reducer {
            step: f64::MIN_POSITIVE,
            ..Reducer::default()
        };
        let full = Settings::new(1.0, 1.0, 48_000.0);
        reducer.sample_and_hold([0.0; 2], &full);
        assert_eq!(reducer.step, 0.0);

        let nearest = Settings::new(1.0, 1.0_f32.next_down(), 48_000.0);
        reducer.sample_and_hold([0.0; 2], &nearest);
        assert_eq!(reducer.step, nearest.step / 1000.0);
    }

    #[test]
    fn quantization_preserves_repeated_subtraction_at_bin_boundaries() {
        // At the transition through 1.0 a skipped final subtraction can
        // leave a positive residual and incorrectly select the next bin.
        let edge = 1.0882352941176467;
        assert_eq!(round_away(edge, 0.02941176470588233), edge);
        assert_eq!(
            round_away(1.5000869545430093, 0.005495461038934252),
            1.500260863629047
        );
        // Five subtractions of 0.2 leave a tiny positive offset, so the
        // reference takes one more step. Direct division would return 1.0.
        for sign in [-1.0, 1.0] {
            assert_eq!(round_away(sign, 0.2), sign * 1.2);
            assert_eq!(
                round_away(sign * 4.096, 0.001),
                sign * 4.096_999_999_999_702
            );
            assert_eq!(round_away(sign * 512.0625, 0.125), sign * 512.125);
        }
    }

    #[test]
    fn skipped_steps_match_individual_subtractions_bit_for_bit() {
        // The last step size produces halfway rounding between 1 and 2.
        let steps = [
            1.0 / 4096.0,
            0.00051,
            0.0016666666666667,
            1.0 / 1024.0 + f64::EPSILON / 2.0,
        ];
        for step in steps {
            for bins in [32, 33, 127, 256, 511, 1024, 1536, 2048, 4095] {
                let edge = f64::from(bins) * step;
                for magnitude in [edge.next_down(), edge, edge.next_up()] {
                    let mut offset = magnitude;
                    while offset > 0.0 {
                        offset -= step;
                    }
                    for sign in [-1.0, 1.0] {
                        let expected = sign * (magnitude - offset);
                        let actual = round_away(sign * magnitude, step);
                        assert_eq!(actual.to_bits(), expected.to_bits(), "{magnitude} / {step}");
                    }
                }
            }
        }
    }

    #[test]
    fn overload_cannot_stall_a_smoothed_quantizer() {
        let mut reducer = Reducer::default();
        let target = Settings::new(1.0, 0.0, 44_100.0);
        let peak = f64::from(f32::MAX);
        let mut output = [0.0; 2];
        for _ in 0..256 {
            let held = reducer.sample_and_hold([peak, -peak], &target);
            output = reducer.quantize(held);
            assert!(output.iter().all(|sample| sample.is_finite()));
        }
        assert!(output[0] > 1.0 && output[1] < -1.0);
        assert_eq!(output[0], -output[1]);
    }
}
