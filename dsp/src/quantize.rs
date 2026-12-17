//! Shared quantization steps, noise shaping and rounding decisions.
use crate::{Kernel, Precision, noise};

pub const CD: f64 = 32768.0;
pub const HD: f64 = 8388608.0;
// Include the last float rounding of a preceding processor.
pub(crate) const GUARD_PEAK: f64 = ((u32::MAX as f64 * 1.18e-17) as f32).next_up() as f64;

/// The step above the lower candidate, including on an exact integer.
/// Adding first can round -1e-20 + 1 to 1 and skip the zero code.
#[inline]
pub fn upper_step(x: f64) -> f64 {
    x.floor() + 1.
}

#[derive(Debug, Clone, Copy)]
pub struct Scale {
    pub input: f64,
    pub output: f64,
}

impl Scale {
    /// Below CD resolution one rounded-up guard sample can become
    /// a full 1/8-scale step. Keep the ordinary CD and HD noise floors.
    #[inline]
    pub(crate) fn should_quantize_as_zero(self, sample: f64) -> bool {
        sample == 0. || (self.input < CD && sample.abs() <= GUARD_PEAK)
    }

    // The controls and the final multiplier are rounded to float in both paths.
    pub fn new(resolution: f32, derez: f32) -> Self {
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

pub fn depth(rate: f64) -> usize {
    ((17.0 * crate::math::scale(rate)) as usize).clamp(3, 98)
}

pub trait Rounding: Default + Send {
    fn output(&mut self, sample: f64, scale: Scale, depth: usize) -> f64;
}

/// Stereo word-length reducers that choose codes without random dither.
#[derive(Debug, Default)]
pub struct Quantized<R> {
    channels: [R; 2],
}

impl<R> Quantized<R> {
    #[inline]
    pub fn process(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        round: impl Fn(&mut R, f64) -> f64,
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let a = noise::flush_tiny(*l);
            let b = noise::flush_tiny(*r);
            *l = round(&mut self.channels[0], a);
            *r = round(&mut self.channels[1], b);
        }
    }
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
        self.process(left, right, |channel, input| {
            channel.output(input, scale, depth)
        });
    }
}

impl Rounding for Benford {
    fn output(&mut self, sample: f64, scale: Scale, _: usize) -> f64 {
        if scale.should_quantize_as_zero(sample) {
            self.shaping = 0.;
            return 0.;
        }
        (self.quantize(sample * scale.input) / scale.output).clamp(-1., 1.)
    }
}

/// Monitoring2, Dark and Beam store the choices and sum the slopes
/// at single precision, even for a double-precision host.
#[derive(Debug)]
pub struct Dark32 {
    history: [f32; 100],
    quiet: crate::stages::SilentFrames,
}

impl Default for Dark32 {
    fn default() -> Self {
        Self {
            history: [0.0; 100],
            quiet: Default::default(),
        }
    }
}

impl Dark32 {
    /// Dark and Beam use the same candidates and history, but score
    /// departures from the current slope differently.
    #[inline]
    pub fn choose(
        &mut self,
        sample: f64,
        scale: Scale,
        depth: usize,
        score: impl Fn(f32, f32) -> f32,
    ) -> f64 {
        // Guard noise can come from a monitor mode or an earlier processor.
        // With zero history it is below half a step even at 24 bits.
        let idle = self.quiet.advance_while(sample.abs() <= GUARD_PEAK);
        if idle != 0 {
            if idle == 1 {
                self.history.fill(0.);
            }
            // With the history cleared, the guard is below half a step,
            // so both the Dark and Beam scores choose zero.
            return 0.;
        }

        let mut slew = 0_f32;
        for pair in self.history[..=depth].windows(2) {
            slew += pair[1] - pair[0];
        }
        let input = sample * scale.input;
        let lower = input.floor() as i32;
        let upper = upper_step(input) as i32;
        let distance = |candidate: i32| score(self.history[0] - candidate as f32, slew);
        let choice = if distance(lower) < distance(upper) {
            lower
        } else {
            upper
        };
        self.history.copy_within(..=depth, 1);
        self.history[0] = choice as f32;
        f64::from(choice) / scale.output
    }
}

impl Rounding for Dark32 {
    fn output(&mut self, sample: f64, scale: Scale, depth: usize) -> f64 {
        self.choose(sample, scale, depth, |delta, slew| {
            (delta - slew / depth as f32).abs()
        })
    }
}

#[derive(Debug, Default)]
pub struct ShapedDark {
    history: Dark,
    feedback: TenNines,
}

impl Rounding for ShapedDark {
    fn output(&mut self, sample: f64, scale: Scale, depth: usize) -> f64 {
        self.feedback
            .quantize(&mut self.history, sample * scale.input, depth)
            / scale.output
    }
}

// Dark chooses the integer step whose slope best matches recent history.
// The sum and distance tests round to f32 even in the double-precision path.
#[derive(Debug)]
pub struct Dark {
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
    pub fn quantize(&mut self, input: f64, depth: usize) -> f64 {
        self.select(input, depth).0
    }

    // Feed back the distance from the actual lower candidate. Above
    // the integer range both candidates coincide, so the error is zero.
    fn select(&mut self, input: f64, depth: usize) -> (f64, f64) {
        let mut slew = 0.0_f32;
        for pair in self.history[..=depth].windows(2) {
            slew = (f64::from(slew) + (pair[1] - pair[0])) as f32;
        }
        slew /= depth as f32;
        let distance =
            |candidate: f64| (self.history[0] - candidate - f64::from(slew)).abs() as f32;
        let lower = f64::from(input.floor() as i32);
        let upper = f64::from(upper_step(input) as i32);
        let selected = if distance(lower) < distance(upper) {
            lower
        } else {
            upper
        };
        self.history.copy_within(..=depth, 1);
        self.history[0] = selected;
        (selected, lower - selected)
    }
}

/// Ten Nines accumulates rounding error with alternating polarity.
/// Its odd and even accumulators are exact negatives, so only the
/// correction for the next sample needs to be stored.
#[derive(Debug, Default)]
pub(crate) struct TenNines {
    next: f64,
}

impl TenNines {
    const DECAY: f64 = 0.9999999999;

    pub(crate) fn quantize(&mut self, history: &mut Dark, input: f64, depth: usize) -> f64 {
        // A periodic waveform can keep the same phase choosing the
        // upper candidate. Allow one step per remembered slope, so the
        // correction stays bounded for sustained periodic input.
        let span = depth as f64;
        let correction = self.next.clamp(-span, span);
        let (sample, error) = history.select(input + correction, depth);
        // Preserve both rounding points in the original pair of updates.
        self.next = error * Self::DECAY - correction * Self::DECAY;
        sample
    }
}

#[derive(Debug)]
pub struct Benford {
    bins: [f64; 11],
    pub shaping: f64,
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

    pub fn quantize(&mut self, dry: f64) -> f64 {
        // Only the conversion to quantizer units can overflow. A
        // saturated sample has no representable fractional error.
        if !dry.is_finite() {
            self.shaping = 0.;
            return dry;
        }
        let shaped = dry - self.shaping;
        let mut decay = false;
        let (lower, lower_score) = self.score(shaped.floor(), &mut decay);
        let (upper, upper_score) = self.score(shaped.ceil(), &mut decay);
        // Emit the candidate we scored. On an exact code the two agree.
        let (bin, output) = if lower_score < upper_score {
            (lower, shaped.floor())
        } else {
            (upper, shaped.ceil())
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
    pub fn round_legacy(&mut self, x: f64) -> f64 {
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
    pub fn shape_legacy(&mut self, x: f64, dry: f64, scale: f64) -> f64 {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturating_both_dark_candidates_cannot_charge_the_shaper() {
        for input in [
            f64::MAX,
            -f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            4294967296.,
            -4294967296.,
        ] {
            let mut quantizer = ShapedDark::default();
            let unit = Scale {
                input: 1.,
                output: 1.,
            };
            let selected = quantizer.output(input, unit, 17);
            assert_eq!(selected, f64::from(input as i32));
            assert_eq!(quantizer.feedback.next, 0.);
            for _ in 0..128 {
                assert!(quantizer.output(0., unit, 17).abs() <= 1.);
                assert!(quantizer.feedback.next.abs() <= 1.);
            }
        }
    }

    #[test]
    fn the_upper_candidate_cannot_skip_an_integer() {
        for x in [
            -1e-20,
            1_f64.next_down(),
            2_f64.next_down(),
            3_f64.next_down(),
            0.,
            -1.,
        ] {
            let lower = x.floor();
            assert_eq!(upper_step(x) - lower, 1.);
        }
        assert_eq!(upper_step(-1e-20), 0.);
    }

    #[test]
    fn ten_nines_matches_the_two_original_accumulators_inside_the_bound() {
        let (mut odd, mut even, mut previous) = (0., 0., 0.);
        let mut original = Dark::default();
        let mut shaped = ShapedDark::default();
        let scale = Scale::new(0., 0.);
        let leak = 0.9999999999;
        for i in 0..44100 {
            let dry = (std::f64::consts::TAU * 997. * f64::from(i) / 44100.).sin() * 0.125;
            let (active, other) = if i % 2 == 0 {
                (&mut odd, &mut even)
            } else {
                (&mut even, &mut odd)
            };
            *active = *active * leak + previous;
            *other = *other * leak - previous;
            let input = dry * CD + *active;
            let code = original.quantize(input, 17);
            previous = (input.floor() - code) * leak;
            assert_eq!(
                shaped.output(dry, scale, 17).to_bits(),
                (code / CD).to_bits()
            );
        }
    }

    #[test]
    fn periodic_input_bounds_shaping_error_and_silence_clears_it() {
        for rate in [44100., 48000., 88200., 96000., 132300., 192000.] {
            let depth = depth(rate);
            for resolution in [0., 1.] {
                let scale = Scale::new(resolution, 0.);
                let mut shaped = ShapedDark::default();
                let cycle = [1., 0.5, -0.5, -1., -0.5, 0.5];
                for i in 0..32768 {
                    let x = if i < 30720 { cycle[i % 6] / 32. } else { 0. };
                    let y = shaped.output(x, scale, depth);
                    assert!((y - x).abs() * scale.output <= (depth + 1) as f64);
                    if i >= 32000 {
                        assert_eq!(y, 0.);
                    }
                }
            }
        }
    }

    #[test]
    fn benford_emits_the_code_it_scored_and_recovers_after_overflow() {
        let mut q = Benford::default();
        for input in [0., 1., -1., 3., -5., HD] {
            assert_eq!(q.quantize(input), input);
            assert_eq!(q.shaping, 0.);
        }
        let scale = Scale::new(1., 0.);
        for extreme_input in [f64::MAX, -f64::MAX] {
            assert_eq!(q.output(extreme_input, scale, 17), extreme_input.signum());
            assert_eq!(q.output(0.125, scale, 17), 0.125);
        }
    }

    #[test]
    fn coarse_steps_cannot_promote_a_preceding_processors_guard() {
        let guard = noise::denormal(0., u32::MAX);
        let coarse = Scale::new(0., 0.75);
        assert_eq!(coarse.input, 8.);
        assert!(coarse.should_quantize_as_zero(guard));
        assert!(!Scale::new(1., 0.).should_quantize_as_zero(guard));
        assert!(!Scale::new(0., 0.).should_quantize_as_zero(guard));
        let mut benford = Benford::default();
        let mut slope = Dark32::default();
        assert_eq!(slope.output(0.125, coarse, 17), 0.125);
        for i in 0..4096 {
            assert_eq!(benford.output(guard, coarse, 17), 0.);
            let step = slope.output(guard, coarse, 17);
            if i >= crate::stages::HISTORY_FRAMES {
                assert_eq!(step, 0.);
            }
        }
        assert_eq!(slope.output(0.125, coarse, 17), 0.125);
    }
}
