//! Shared quantization steps, noise shaping and rounding decisions.
use crate::{Kernel, Precision, noise};

pub const CD: f64 = 32768.0;
pub const HD: f64 = 8388608.0;
// Include the last float rounding of a preceding processor.
pub(crate) const GUARD_PEAK: f64 = ((u32::MAX as f64 * 1.18e-17) as f32).next_up() as f64;

/// A zero-crossing quantizer turns an arbitrarily small rounding
/// residue into a whole code. Resolve the transition between half
/// and one double-precision ULP at full scale. Never gate the dry path.
#[inline]
pub(crate) fn excitation(sample: f64) -> f64 {
    if sample.abs() >= f64::EPSILON {
        return 1.;
    }
    let x = (sample.abs() * (2. / f64::EPSILON) - 1.).max(0.);
    x * x * (3. - 2. * x)
}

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
        Self::from_steps(base * (1.0 - f64::from(derez)).powf(6.0))
    }

    fn from_steps(steps: f64) -> Self {
        let input = f64::from((steps as f32).max(0.0001));
        Self {
            input,
            output: input.max(8.0),
        }
    }
}

/// At heavy resolution loss the two nominal word lengths can put the
/// same signal on opposite sides of the eight-step output floor. Move
/// between scales in bits while keeping one quantization and one random
/// draw sequence. At full precision always use the requested code grid.
#[derive(Debug, Default)]
pub(crate) struct Resolution(crate::ramp::Switch);

impl Resolution {
    pub(crate) fn steps(&mut self, word: f32, loss: f32, rate: f64) -> impl FnMut() -> Scale {
        let high = noise::RESOLUTIONS.index(word) == 1;
        let factor = (1. - f64::from(loss)).powf(6.);
        let held = Scale::from_steps(if high { HD } else { CD } * factor);
        move || {
            let mix = self.0.advance(high, rate);
            if mix == f64::from(high) || loss == 0. {
                held
            } else {
                let bits = 8. * crate::math::smoothstep(mix);
                Scale::from_steps(CD * bits.exp2() * factor)
            }
        }
    }
}

const MAX_DEPTH: usize = 98;
const CODES: usize = MAX_DEPTH + 1;

/// Duration of the prediction window in native output steps. Only
/// the oldest difference can be fractional. Round the final code once.
#[derive(Debug, Clone, Copy)]
pub struct SlopeWindow {
    whole: usize,
    partial: f32,
    length: f32,
    idle_limit: f64,
    pub(crate) hold: crate::stages::Hold,
    pub(crate) rate: f64,
}

impl SlopeWindow {
    fn at(rate: f64, length: f64) -> Self {
        let length = length.clamp(3., (MAX_DEPTH - 1) as f64);
        Self {
            whole: length as usize,
            partial: length.fract() as f32,
            length: length as f32,
            idle_limit: f64::INFINITY,
            hold: crate::stages::Hold::new(rate, 44100.),
            rate,
        }
    }
    /// Beam scores the *total* change including the current candidate.
    pub fn beam(rate: f64) -> Self {
        // Focus deliberately sustains codes under half a step. Only
        // expire its history at the residual noise floor, even when a
        // coarse DeRez setting puts half a step as high as -24 dBFS.
        Self {
            idle_limit: 1e-6,
            ..Self::at(rate, 18. * rate / 44100. - 1.)
        }
    }
}

pub fn depth(rate: f64) -> SlopeWindow {
    SlopeWindow::at(rate, 17. * rate / 44100.)
}

pub trait Rounding: Default + Send {
    fn output(&mut self, sample: f64, scale: Scale, depth: SlopeWindow) -> f64;
}

/// Stereo word-length reducers that choose codes without random dither.
#[derive(Debug, Default)]
pub struct Quantized<R> {
    resolution: crate::ramp::Switch,
    // Codes, slopes and histogram errors belong to their own grid.
    // Only a word change under intentional loss needs both histories.
    channels: [Option<[R; 2]>; 2],
}

impl<R: Default> Quantized<R> {
    #[inline]
    pub fn process(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        round: impl Fn(&mut R, f64) -> f64,
    ) {
        let [a, b] = self.channels[0].get_or_insert_with(Default::default);
        for (l, r) in left.iter_mut().zip(right) {
            *l = round(a, noise::flush_tiny(*l));
            *r = round(b, noise::flush_tiny(*r));
        }
    }

    #[inline]
    pub fn process_at(
        &mut self,
        left: &mut [f64],
        right: &mut [f64],
        rate: f64,
        [word, loss]: [f32; 2],
        round: impl Fn(&mut R, f64, Scale) -> f64,
    ) {
        let high = noise::RESOLUTIONS.index(word) == 1;
        let factor = (1. - f64::from(loss)).powf(6.);
        let scales = [CD, HD].map(|steps| Scale::from_steps(steps * factor));
        if loss == 0. {
            // A mastering word length must take effect on the first
            // sample. Never mix fractional codes into a clean export.
            self.resolution = Default::default();
        }
        for (l, r) in left.iter_mut().zip(right) {
            let mix = self.resolution.advance(high, rate);
            let a = noise::flush_tiny(*l);
            let b = noise::flush_tiny(*r);
            let render = |bank: &mut Option<[R; 2]>, scale| {
                let [left, right] = bank.get_or_insert_with(Default::default);
                [round(left, a, scale), round(right, b, scale)]
            };
            let [cd, hd] = &mut self.channels;
            [*l, *r] = if mix == 0. {
                *hd = None;
                render(cd, scales[0])
            } else if mix == 1. {
                *cd = None;
                render(hd, scales[1])
            } else {
                // Interpolating the divisor itself would wipe Dark's
                // slope on every sample, including the first reversal.
                crate::math::mix(
                    render(cd, scales[0]),
                    render(hd, scales[1]),
                    crate::math::smoothstep(mix),
                )
            };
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
        let depth = depth(rate);
        self.process_at(left, right, rate, *params, |channel, input, scale| {
            channel.output(input, scale, depth)
        });
    }
}

impl Rounding for Benford {
    fn output(&mut self, sample: f64, scale: Scale, window: SlopeWindow) -> f64 {
        self.prepare(window.rate);
        if scale.should_quantize_as_zero(sample) {
            self.clear_error();
            return 0.;
        }
        (self.quantize(sample * scale.input) / scale.output).clamp(-1., 1.)
    }
}

#[inline]
pub(crate) fn below_half_step(sample: f64, steps: f64) -> bool {
    ((sample.abs() * steps) as f32) < 0.5
}

/// Monitoring2, Dark and Beam round the codes and sum the slopes
/// at single precision, even for a double-precision host.
#[derive(Debug, Default)]
pub struct Dark32 {
    history: Dark,
    input_scale: f64,
    quiet: crate::stages::SilentFrames,
}

impl Dark32 {
    /// Dark and Beam use the same candidates and history, but score
    /// departures from the current slope differently.
    #[inline]
    pub fn choose(
        &mut self,
        sample: f64,
        scale: Scale,
        depth: SlopeWindow,
        score: impl Fn(f32, f32) -> f32,
    ) -> f64 {
        // Nothing in the empty history changes on continued silence.
        if sample == 0. && self.quiet.past_hold_at(depth.hold) {
            return 0.;
        }
        // The float tie at half a step is active on either grid.
        let quiet = sample.abs() <= depth.idle_limit && below_half_step(sample, scale.output);
        let idle = self.quiet.advance_at(quiet, depth.hold);
        if idle != 0 {
            if idle == 1 {
                self.history.clear();
            }
            return 0.;
        }

        // A code from a previous resolution can represent a much louder
        // signal here. The input scale keeps changing even after the
        // output divisor reaches its minimum of eight.
        if self.input_scale != scale.input {
            self.history.clear();
            self.input_scale = scale.input;
        }
        let last = self.history.code(0) as f32;
        let slew = self.history.slope_sum(depth, |sum, older, newer| {
            sum + (older as f32 - newer as f32)
        });
        let (code, _) = self.history.choose(sample * scale.input, |candidate| {
            score(last - candidate as f32, slew)
        });
        code / scale.output
    }
}

impl Rounding for Dark32 {
    fn output(&mut self, sample: f64, scale: Scale, depth: SlopeWindow) -> f64 {
        self.choose(sample, scale, depth, |delta, slew| {
            (delta - slew / depth.length).abs()
        })
    }
}

#[derive(Debug, Default)]
pub struct ShapedDark {
    history: Dark,
    feedback: TenNines,
}

impl Rounding for ShapedDark {
    fn output(&mut self, sample: f64, scale: Scale, depth: SlopeWindow) -> f64 {
        self.feedback
            .quantize(&mut self.history, sample * scale.input, depth)
            / scale.output
    }
}

/// The last rounding decisions, stored as exact integer codes.
/// Keep the full supported range current when the sample rate changes.
#[derive(Debug)]
pub struct Dark {
    // Mirror the ring so even the ordered sum can read one slice.
    codes: [i32; 2 * CODES],
    newest: usize,
    filled: usize,
    // Number of recent codes that can be summed by their endpoints.
    exact: usize,
}

impl Default for Dark {
    fn default() -> Self {
        Self {
            codes: [0; 2 * CODES],
            newest: 0,
            filled: 0,
            exact: CODES,
        }
    }
}

impl Dark {
    pub(crate) fn clear(&mut self) {
        self.filled = 0;
        self.exact = CODES;
    }

    #[inline]
    fn code(&self, age: usize) -> i32 {
        if age >= self.filled {
            return 0;
        }
        self.codes[self.newest + age]
    }

    #[inline]
    fn remember(&mut self, code: i32) {
        self.newest = self.newest.checked_sub(1).unwrap_or(CODES - 1);
        self.codes[self.newest] = code;
        self.codes[self.newest + CODES] = code;
        self.filled = (self.filled + 1).min(CODES);
        self.exact = if code.unsigned_abs() > HD as u32 {
            0
        } else {
            (self.exact + 1).min(CODES)
        };
    }

    // When the codes fit in ±2^23, every difference and partial sum
    // fits in ±2^24. The float sum is exact and only the endpoints
    // remain. Keep the original rounding order for larger codes.
    #[inline]
    fn slew(&self, depth: usize, add: impl Fn(f32, i32, i32) -> f32) -> f32 {
        if depth < self.exact {
            return (self.code(depth) - self.code(0)) as f32;
        }
        let count = self.filled.min(depth + 1);
        let history = &self.codes[self.newest..self.newest + count];
        let mut sum = 0.;
        for pair in history.windows(2) {
            sum = add(sum, pair[1], pair[0]);
        }
        // After reset the oldest valid code borders a zero. Any
        // further differences are 0 - 0 and have no effect.
        if count <= depth {
            sum = add(sum, 0, history[count - 1]);
        }
        sum
    }

    #[inline]
    fn slope_sum(&self, window: SlopeWindow, add: impl Fn(f32, i32, i32) -> f32) -> f32 {
        let n = window.whole;
        let sum = self.slew(n, add);
        if window.partial == 0. {
            return sum;
        }
        let difference = f64::from(self.code(n + 1)) - f64::from(self.code(n));
        sum + window.partial * difference as f32
    }

    // Above the integer range both candidates coincide, so their
    // difference is zero and cannot charge the error shaper.
    #[inline]
    fn choose(&mut self, input: f64, distance: impl Fn(i32) -> f32) -> (f64, f64) {
        let lower = input.floor() as i32;
        let upper = upper_step(input) as i32;
        let selected = if distance(lower) < distance(upper) {
            lower
        } else {
            upper
        };
        self.remember(selected);
        (f64::from(selected), f64::from(lower) - f64::from(selected))
    }

    pub fn quantize(&mut self, input: f64, depth: SlopeWindow) -> f64 {
        self.select(input, depth).0
    }

    fn select(&mut self, input: f64, depth: SlopeWindow) -> (f64, f64) {
        let last = f64::from(self.code(0));
        let slew = self.slope_sum(depth, |sum, older, newer| {
            (f64::from(sum) + (f64::from(older) - f64::from(newer))) as f32
        }) / depth.length;
        self.choose(input, |candidate| {
            (last - f64::from(candidate) - f64::from(slew)).abs() as f32
        })
    }
}

/// Ten Nines accumulates rounding error with alternating polarity.
/// Its odd and even accumulators are exact negatives, so only the
/// correction for the next sample needs to be stored.
#[derive(Debug, Default)]
pub(crate) struct TenNines {
    errors: crate::dither::DrawHistory<f64, 8>,
}

impl TenNines {
    const DECAY: f64 = 0.9999999999;

    pub(crate) fn quantize(&mut self, history: &mut Dark, input: f64, depth: SlopeWindow) -> f64 {
        // Keep the alternating pair one design tick apart. Limit a
        // recurring pattern to the original 17 steps at every rate.
        self.errors.prepare(depth.rate);
        let correction = self.errors.previous().clamp(-17., 17.);
        let (sample, error) = history.select(input + correction, depth);
        // Preserve both rounding points in the original pair of updates.
        self.errors
            .push(error * Self::DECAY - correction * Self::DECAY);
        sample
    }
}

#[derive(Debug)]
pub struct Benford {
    bins: [f64; 11],
    pub shaping: f64,
    errors: crate::dither::DrawHistory<f64, 8>,
}

impl Default for Benford {
    fn default() -> Self {
        Self {
            bins: Self::TARGET,
            shaping: 0.0,
            errors: Default::default(),
        }
    }
}

impl Benford {
    const TARGET: [f64; 11] = [
        1000.0, 301.0, 176.0, 125.0, 97.0, 79.0, 67.0, 58.0, 51.0, 46.0, 1000.0,
    ];

    pub fn prepare(&mut self, rate: f64) {
        self.errors.prepare(rate);
    }
    pub fn clear_error(&mut self) {
        self.shaping = 0.;
        self.errors.clear();
    }
    pub fn quantize(&mut self, dry: f64) -> f64 {
        // Only the conversion to quantizer units can overflow. A
        // saturated sample has no representable fractional error.
        if !dry.is_finite() {
            self.clear_error();
            return dry;
        }
        self.shaping = self.errors.previous();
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
        self.errors.push(self.shaping);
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
        self.shaping = self.errors.previous();
        let output = self.round_legacy((x - self.shaping) * scale) / scale;
        self.shaping += output - dry;
        self.errors.push(self.shaping);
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
    fn zero_crossing_excitation_preserves_resolvable_inputs() {
        for polarity in [-1., 1.] {
            let ulp = polarity * f64::EPSILON;
            assert_eq!(excitation(0.5 * ulp), 0.);
            assert_eq!(excitation(0.75 * ulp), 0.5);
            assert_eq!(excitation(ulp), 1.);
            assert_eq!(excitation(polarity * 1e-6), 1.);
        }
    }

    #[test]
    fn slope_matches_the_ordered_sum_at_every_supported_depth() {
        let mut history = Dark::default();
        let mut codes = [0; CODES];
        let hd = HD as i32;
        for i in 0..7 * CODES {
            if i == 3 * CODES + 7 {
                history.clear();
                codes.fill(0);
            }
            let code = match i / CODES {
                1 | 3 => [hd + 1, i32::MIN, 0, i32::MAX, -hd - 1][i % 5],
                _ => [hd, 1, -hd, -1, 0][i % 5],
            };
            history.remember(code);
            codes.rotate_right(1);
            codes[0] = code;
            let (mut single, mut wide) = (0_f32, 0_f32);
            for (depth, pair) in codes.windows(2).enumerate() {
                single += pair[1] as f32 - pair[0] as f32;
                wide = (f64::from(wide) + (f64::from(pair[1]) - f64::from(pair[0]))) as f32;
                let depth = depth + 1;
                assert_eq!(history.code(depth), codes[depth]);
                assert_eq!(
                    history.slew(depth, |sum, a, b| sum + (a as f32 - b as f32)),
                    single
                );
                assert_eq!(
                    history.slew(
                        depth,
                        |sum, a, b| (f64::from(sum) + (f64::from(a) - f64::from(b))) as f32
                    ),
                    wide
                );
            }
        }
    }

    #[test]
    fn half_step_preserves_the_single_precision_tie() {
        for steps in [8., CD, HD] {
            let tie = 0.5_f64.midpoint(f64::from(0.5_f32.next_down())) / steps;
            assert!(below_half_step(tie.next_down(), steps));
            assert!(!below_half_step(tie, steps));
            for sign in [-1., 1.] {
                assert!(below_half_step(
                    sign * f64::from(0.5_f32.next_down()) / steps,
                    steps
                ));
                assert!(!below_half_step(sign * 0.5_f64.next_down() / steps, steps));
                assert!(!below_half_step(sign * 0.5 / steps, steps));
            }
        }
    }

    #[test]
    fn dark_codes_cannot_cross_resolutions_even_with_the_same_output_divisor() {
        for (previous, next, signal) in [
            (Scale::new(1., 0.), Scale::new(0., 0.), 1. / HD),
            (Scale::new(0., 0.), Scale::new(0., 0.75), 1. / 8192.),
            (Scale::new(0., 0.75), Scale::new(0., 1.), 0.125),
        ] {
            let mut channel = Dark32::default();
            for _ in 0..1024 {
                assert_eq!(channel.output(signal, previous, depth(44100.)), signal);
            }
            let mut fresh = Dark32::default();
            for _ in 0..1024 {
                assert_eq!(
                    channel.output(1. / HD, next, depth(44100.)),
                    fresh.output(1. / HD, next, depth(44100.))
                );
            }
        }
    }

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
            let selected = quantizer.output(input, unit, depth(44100.));
            assert_eq!(selected, f64::from(input as i32));
            assert_eq!(quantizer.feedback.errors.previous(), 0.);
            for _ in 0..128 {
                assert!(quantizer.output(0., unit, depth(44100.)).abs() <= 1.);
                assert!(quantizer.feedback.errors.previous().abs() <= 1.);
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
            let code = original.quantize(input, depth(44100.));
            previous = (input.floor() - code) * leak;
            assert_eq!(
                shaped.output(dry, scale, depth(44100.)).to_bits(),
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
                    assert!((y - x).abs() * scale.output <= 18.);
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
            assert_eq!(
                q.output(extreme_input, scale, depth(44100.)),
                extreme_input.signum()
            );
            assert_eq!(q.output(0.125, scale, depth(44100.)), 0.125);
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
        assert_eq!(slope.output(0.125, coarse, depth(44100.)), 0.125);
        for i in 0..4096 {
            assert_eq!(benford.output(guard, coarse, depth(44100.)), 0.);
            let step = slope.output(guard, coarse, depth(44100.));
            if i >= crate::stages::HISTORY_FRAMES {
                assert_eq!(step, 0.);
            }
        }
        assert_eq!(slope.output(0.125, coarse, depth(44100.)), 0.125);
    }
}
