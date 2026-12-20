//! Shared stages in the cabinet and amplifier models. The processors decide
//! where to filter, where to clip and how much low end to feed back.
#![expect(
    clippy::approx_constant,
    reason = "These rounded limits set the original transfer curves"
)]

use std::mem;

use crate::{
    Kernel, Precision, TickRun,
    convolution::{StereoHistory, Tap},
    math, noise,
    resample::Smoothed,
};

pub use crate::clip::SINE_LIMIT as LIMIT;

/// The gain stages and their alternating states run at 96 kHz. At that
/// setting the original cabinet updates every other sample (48 kHz).
/// Keep the final dry contribution at the host bandwidth.
pub type Amplifier<T> = crate::resample::Calibrated<T, 4, Output, 96000, crate::resample::Blend<3>>;

#[derive(Debug, Default)]
pub struct Output;
impl crate::resample::Direct<4> for Output {
    fn send(input: [f64; 2]) -> [f64; 2] {
        preamp_input(input)
    }
    fn direct(input: [f64; 2], p: &[f32; 4]) -> [f64; 2] {
        input.map(|x| x * f64::from(p[2]) * (1. - f64::from(p[3])))
    }
}

/// Tone at zero closes the power stage while the preamp keeps running.
/// Limit an upward sweep to full travel in 8 ms. The first control and
/// any downward change take effect immediately, including a full mute.
#[derive(Debug, Default)]
pub struct Tone(Option<f64>);

impl Tone {
    #[inline]
    pub fn lowpass(&mut self, target: f64, rate: f64) -> f64 {
        let position = self.0.get_or_insert(target);
        *position = target.min(*position + 125.0 / rate);
        *position / rate * 22050.0
    }
}

pub fn cutoff(tone: f64, rate: f64) -> f64 {
    ((15000.0 + tone * 10000.0) / rate).clamp(0.001, 0.49)
}

pub fn fractions(noise: &noise::Stereo) -> [f64; 2] {
    [noise.left, noise.right].map(|seed| f64::from(seed) / noise::UINT_MAX)
}

/// CrickBass always drives these cabinets at 48 kHz. The first tap
/// reads the previous cabinet frame and all tap ages are integral.
#[derive(Debug)]
pub struct Cabinet<const N: usize> {
    history: [f64; N],
    newest: usize,
    before: f64,
    after: f64,
}

impl<const N: usize> Default for Cabinet<N> {
    fn default() -> Self {
        const { assert!(N > 0) }
        Self {
            history: [0.; N],
            newest: 0,
            before: 0.,
            after: 0.,
        }
    }
}

/// CrickBass feeds the bass and combo cabinets independently. Their
/// first 81 tap ages agree. Only the combo has one more delayed tap.
#[derive(Debug)]
pub struct BassCabinets {
    history: [[f64; crate::convolution::cabinets::SMALL_COMBO.len()]; 2],
    newest: usize,
    before: [f64; 2],
    after: [f64; 2],
}
impl Default for BassCabinets {
    fn default() -> Self {
        Self {
            history: [[0.; crate::convolution::cabinets::SMALL_COMBO.len()]; 2],
            newest: 0,
            before: [0.; 2],
            after: [0.; 2],
        }
    }
}

impl BassCabinets {
    #[inline]
    pub fn color(&mut self, input: [f64; 2]) -> [f64; 2] {
        use crate::convolution::cabinets::{BASS_AMP, SMALL_COMBO};
        const N: usize = SMALL_COMBO.len();
        const {
            assert!(N == BASS_AMP.len() + 1);
        }

        let driven: [f64; 2] = std::array::from_fn(|ch| {
            (input[ch] + mem::replace(&mut self.before[ch], input[ch])) / 3.
        });
        let mut colored = driven;
        let at = self.newest;
        let [bass, combo] = &self.history;
        let final_index = at.checked_sub(1).unwrap_or(N - 1);
        let first = (N - at).min(N - 1);
        for (begin, count, tap) in [(at, first, 0), (0, N - 1 - first, first)] {
            let history = bass[begin..begin + count]
                .iter()
                .zip(&combo[begin..begin + count]);
            for ((&low, &high), (&lt, &ht)) in
                history.zip(BASS_AMP[tap..].iter().zip(&SMALL_COMBO[tap..]))
            {
                colored[0] += low * lt.gain(low.abs());
                colored[1] += high * ht.gain(high.abs());
            }
        }
        let last = combo[final_index];
        colored[1] += last * SMALL_COMBO[N - 1].gain(last.abs());
        self.newest = final_index;
        std::array::from_fn(|ch| {
            self.history[ch][final_index] = driven[ch];
            (colored[ch] + mem::replace(&mut self.after[ch], colored[ch])) / 3. / 4.
        })
    }
}

impl<const N: usize> Cabinet<N> {
    #[inline]
    pub fn color(&mut self, input: f64, response: &[Tap]) -> f64 {
        let driven = (input + mem::replace(&mut self.before, input)) / 3.0;
        let mut colored = driven;
        let (older, newer) = self.history.split_at(self.newest);
        let (near, far) = response.split_at(newer.len().min(response.len()));
        for (history, taps) in [(newer, near), (older, far)] {
            for (&sample, &tap) in history.iter().zip(taps) {
                colored += sample * tap.gain(sample.abs());
            }
        }
        self.newest = self.newest.checked_sub(1).unwrap_or(N - 1);
        self.history[self.newest] = driven;
        (colored + mem::replace(&mut self.after, colored)) / 3.0 / 4.0
    }
}

/// The stereo amps blend the input before the cabinet and again at
/// the output. Only the cabinet return needs rate conversion. Sampling
/// the final dry path at the cabinet rate would skip host frames.
#[derive(Debug, Default)]
pub struct Cabinets<const N: usize> {
    history: StereoHistory<N>,
    before: [f64; 2],
    after: [f64; 2],
    previous: [f64; 2],
    interpolation: Smoothed,
}

#[derive(Debug)]
pub struct Mix {
    pub response: &'static [Tap],
    pub variation: [f64; 2],
    pub output: f64,
    pub wet: f64,
}

/// Keep extreme input out of slow preamp filters. The dry signal
/// stays separate, and the first 18 dB above full scale pass unchanged.
#[inline]
pub fn preamp_input(dry: [f64; 2]) -> [f64; 2] {
    dry.map(|sample| crate::clip::soft_limit(sample, 8.))
}

// This branch bypasses the power stage, and the cabinet taps multiply
// each sample by a gain that grows with its level. Keep 6 dB of headroom
// and taper smoothly toward 2.5 before weighting by Dry/Wet.
#[inline]
fn cabinet_send(sample: f64) -> f64 {
    let level = sample.abs();
    if level <= 2. {
        sample
    } else {
        (2.5 - 0.25 / (level - 1.5)).copysign(sample)
    }
}

/// The amplifier runs independently of its cabinet return. Changes to
/// the controls retune the preamp before the first tick in each run.
pub trait Model: Default + Send {
    type Settings;
    const RESPONSE: &'static [Tap];
    const VARIATION: [f64; 2];

    fn tune(&mut self, rate: f64, params: &[f32; 4]) -> Self::Settings;
    fn amplify(
        &mut self,
        dry: [f64; 2],
        random: [f64; 2],
        settings: &mut Self::Settings,
    ) -> [f64; 2];
}

/// The control clock, cabinet updates, random draws and interpolation
/// schedule are common to the six stereo amp models.
#[derive(Debug, Default)]
pub struct Chain<M, const N: usize> {
    amp: M,
    cabinets: Cabinets<N>,
    noise: noise::Stereo,
}

impl<M: Model, const N: usize> Kernel<4> for Chain<M, N> {
    const GROUP_TICKS: bool = true;
    const GROUP_RUNS: bool = true;

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let run = TickRun {
            controls: *params,
            len: left.len(),
            changed: false,
        };
        self.process(precision, rate, &[run], left, right);
    }

    fn render_runs(&mut self, rate: f64, runs: &[TickRun<4>], left: &mut [f64], right: &mut [f64]) {
        self.process(Precision::Double, rate, runs, left, right);
    }
}

impl<M: Model, const N: usize> Chain<M, N> {
    fn process(
        &mut self,
        precision: Precision,
        rate: f64,
        runs: &[TickRun<4>],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.cabinets.configure(rate);
        // At the design rate eight ticks always supply four cabinet
        // inputs. Which half of each pair depends on the preceding block.
        let grouped = if rate == 96_000. {
            left.len() / 8 * 8
        } else {
            0
        };
        let first = usize::from(!self.cabinets.interpolation.updates(1).has_tick());
        let mut send = [[0.; 2]; 4];
        let mut weights = [[0.; 2]; 4];
        let mut levels = [0.; 4];
        // Drive consumes the real generator exactly once per tick. Only the
        // single-precision path needs another cursor to dither the returns.
        let mut dither = self.noise.clone();
        let mut finish = |frame| {
            if precision.is_single() {
                dither.output(frame, precision)
            } else {
                frame
            }
        };
        let mut t = 0;
        for run in runs {
            let mut settings = self.amp.tune(rate, &run.controls);
            let mix = Mix {
                response: M::RESPONSE,
                variation: M::VARIATION,
                output: f64::from(run.controls[2]),
                wet: f64::from(run.controls[3]),
            };
            for _ in 0..run.len {
                let dry = self.noise.high_gain_input(left[t], right[t]);
                let random = fractions(&self.noise);
                self.noise.advance();
                let driven = self.amp.amplify(dry, random, &mut settings);
                if t < grouped {
                    if t % 2 == first {
                        let index = t % 8 / 2;
                        send[index] = self.cabinets.drive(mix.input(dry, driven));
                        weights[index] = std::array::from_fn(|ch| random[ch] * M::VARIATION[ch]);
                        levels[index] = mix.output;
                    }
                    if t % 8 == 7 {
                        let frames = self.cabinets.history.color_four(send, M::RESPONSE);
                        for j in 0..8 {
                            if self.cabinets.interpolation.advance() {
                                let k = j / 2;
                                self.cabinets.return_frame(frames[k], weights[k], levels[k]);
                            }
                            let at = t - 7 + j;
                            [left[at], right[at]] = finish(self.cabinets.interpolation.frame());
                        }
                    }
                } else {
                    let frame = self.cabinets.process(dry, driven, random, &mix);
                    [left[t], right[t]] = finish(frame);
                }
                t += 1;
            }
        }
    }
}

impl Mix {
    #[inline]
    fn input(&self, dry: [f64; 2], driven: [f64; 2]) -> [f64; 2] {
        if self.wet == 1. {
            driven
        } else {
            math::mix(dry.map(cabinet_send), driven, self.wet)
        }
    }
}

impl<const N: usize> Cabinets<N> {
    #[inline]
    fn drive(&mut self, input: [f64; 2]) -> [f64; 2] {
        let prior = mem::replace(&mut self.before, input);
        std::array::from_fn(|ch| (input[ch] + prior[ch]) / 3.)
    }

    #[inline]
    fn return_frame(&mut self, result: [f64; 2], weights: [f64; 2], output: f64) {
        let previous = mem::replace(&mut self.after, result);
        let frame = std::array::from_fn(|ch| {
            let colored = (result[ch] + previous[ch]) / 3. / 4.;
            let weight = weights[ch];
            let blended = colored * (1.0 - weight) + self.previous[ch] * weight;
            self.previous[ch] = colored;
            blended * output
        });
        self.interpolation.push(frame);
    }

    pub fn configure(&mut self, rate: f64) {
        self.interpolation.configure(math::scale(rate));
    }

    pub fn process(
        &mut self,
        dry: [f64; 2],
        driven: [f64; 2],
        random: [f64; 2],
        mix: &Mix,
    ) -> [f64; 2] {
        if self.interpolation.advance() {
            let input = self.drive(mix.input(dry, driven));
            let frame = self.history.color(input, mix.response);
            let weights = std::array::from_fn(|ch| random[ch] * mix.variation[ch]);
            self.return_frame(frame, weights, mix.output);
        }
        self.interpolation.frame()
    }
}

#[inline]
pub fn randomize(previous: &mut f64, signal: f64, weight: f64, output: f64) -> f64 {
    *previous = (signal * (1.0 - weight) + *previous * weight) * output;
    *previous
}

#[inline]
pub fn lowpass(history: &mut f64, signal: f64, amount: f64) -> f64 {
    *history = math::one_pole(*history, signal, amount);
    *history
}

pub fn geometry(rate: f64) -> [Reflection; 3] {
    let diagonal = ((0.000861678 * rate) as usize).min(127);
    let side = (diagonal as f64 / std::f64::consts::SQRT_2) as usize;
    [usize::midpoint(side, diagonal), side, diagonal].map(Reflection::new)
}

/// A fixed pair of delays with the original tap's average response.
#[derive(Debug, Clone, Copy)]
pub struct Reflection {
    early: usize,
    late: usize,
    weight: f64,
}

impl Reflection {
    pub fn new(offset: usize) -> Self {
        // The original speaker alternated two 128-frame lines while
        // counting down through 129 positions. Each tap switched between
        // two ages. Keep their proportions without moving the delay.
        let offset = offset.min(127);
        let (early, late, late_frames) = if offset.is_multiple_of(2) {
            (offset, offset + 130, offset)
        } else {
            (offset + 1, offset + 129, 128 - offset)
        };
        Self {
            early,
            late,
            weight: late_frames as f64 / 129.,
        }
    }
}

#[derive(Debug)]
struct Reflections {
    history: [f64; 256],
    cursor: usize,
}

impl Default for Reflections {
    fn default() -> Self {
        Self {
            history: [0.; 256],
            cursor: 0,
        }
    }
}

impl Reflections {
    fn reflect<const N: usize>(&mut self, input: f64, taps: &[Reflection; N]) -> f64 {
        // Read first. A delay of 256 still needs the sample at the cursor.
        let at = |age| self.history[(self.cursor + age) % self.history.len()];
        let mut sum = 0.;
        for tap in taps {
            let early = if tap.early == 0 { input } else { at(tap.early) };
            sum += early * (1. - tap.weight) + at(tap.late) * tap.weight;
        }
        self.history[self.cursor] = input;
        self.cursor = self.cursor.checked_sub(1).unwrap_or(self.history.len() - 1);
        sum
    }
}

#[derive(Debug, Default)]
pub struct Speaker {
    delay: Reflections,
    send: f64,
    returned: f64,
    bass: f64,
}

impl Speaker {
    #[inline]
    pub fn release(&mut self, decay: Decay, eq: f64) {
        let keep = decay.feedback(eq);
        self.send *= keep;
        self.returned *= keep;
        self.bass *= keep;
    }

    pub fn bleed<const TAPS: usize>(
        &mut self,
        signal: f64,
        eq: f64,
        amount: f64,
        taps: &[Reflection; TAPS],
    ) -> f64 {
        let send = lowpass(&mut self.send, signal, eq);
        let reflected = self.delay.reflect(send, taps);
        signal + lowpass(&mut self.returned, reflected, eq) * amount
    }

    #[inline]
    pub fn bass(&mut self, signal: f64, eq: f64) -> f64 {
        lowpass(&mut self.bass, signal, eq)
    }
}

#[inline]
pub fn saturate(signal: f64, gain: f64) -> f64 {
    let wet = (signal * gain).abs().min(LIMIT).sin();
    if signal > 0.0 { wet } else { -wet }
}

#[inline]
pub fn skew(previous: &mut f64, signal: f64) -> f64 {
    let change = signal - mem::replace(previous, signal);
    let magnitude = change.abs().min(3.1415926).sin();
    (if change > 0.0 { magnitude } else { -magnitude }) * signal
}

#[inline]
pub fn offset(signal: f64, eq: f64) -> f64 {
    (1.0 - eq + signal.abs() * eq).clamp(0.0, 1.0)
}

#[inline]
fn bend(x: f64) -> f64 {
    // A saturated stage always uses the same rounded sine endpoint.
    if x < LIMIT {
        x.sin() * LIMIT
    } else {
        LIMIT.sin() * LIMIT
    }
}

#[inline]
fn rectify(x: f64, skew: f64, bent: f64) -> f64 {
    let dry = x * (-0.57079633 + skew);
    let wet = bent * (LIMIT + skew);
    if x > 0.0 { dry + wet } else { dry - wet }
}

#[inline]
pub fn single(x: f64, skew: f64) -> f64 {
    rectify(x, skew, bend(x.abs() + skew) + skew)
}

#[inline]
pub fn double(x: f64, skew: f64) -> f64 {
    rectify(x, skew, bend(bend(x.abs() + skew) + skew))
}

#[inline]
pub fn power(x: f64, skew: f64) -> f64 {
    rectify(x, skew, bend(x.abs() + skew))
}

/// Bias follows the input for just one sample as it travels through the stages.
#[derive(Debug, Default, Clone, Copy)]
pub struct Bias {
    pub skew: f64,
    pub offset: f64,
}

impl Bias {
    #[inline]
    fn relax(&mut self) {
        self.skew /= 2.0;
        self.offset = (1.0 + self.offset) / 2.0;
    }
}

#[derive(Debug)]
pub struct BassSettings {
    pub drive: f64,
    pub trim: f64,
    pub eq: f64,
    pub bleed: f64,
    pub speaker_eq: f64,
    pub fill: f64,
    pub taps: [Reflection; 3],
    pub output: f64,
}

/// BigAmp and the left path of CrickBass. The models cut different amounts
/// of bass at the middle stages.
#[derive(Debug, Default)]
pub struct Bass {
    previous: f64,
    input_low: f64,
    driven_low: f64,
    middle: [[f64; 2]; 2],
    power_low: f64,
    speaker: Speaker,
}

impl Bass {
    #[inline]
    pub fn release(&mut self, decay: Decay, settings: &BassSettings) {
        let keep = decay.feedback(settings.eq);
        self.input_low *= keep;
        self.driven_low *= keep;
        for stage in &mut self.middle {
            stage[0] *= keep;
            stage[1] *= keep;
        }
        self.power_low *= keep;
        self.speaker.release(decay, settings.speaker_eq);
    }

    #[inline]
    pub fn input(&mut self, x: f64, bias: &mut Bias, trim: f64) -> f64 {
        let amount = skew(&mut self.previous, x);
        bias.skew = (amount + amount * trim) / 2.0;
        x * trim
    }

    #[inline]
    pub fn preamp(&mut self, x: f64, bias: &mut Bias, settings: &BassSettings) -> f64 {
        let mut driven = x * settings.drive;
        bias.offset = offset(driven, settings.eq);
        let eq = bias.offset * settings.eq;
        driven -= lowpass(&mut self.input_low, driven, eq) * settings.trim;
        let distorted = double(driven, bias.skew);
        distorted - lowpass(&mut self.driven_low, distorted, eq) * settings.trim
    }

    #[inline]
    pub fn middle(
        &mut self,
        index: usize,
        x: f64,
        bias: &mut Bias,
        settings: &BassSettings,
        cut: f64,
    ) -> f64 {
        let [bass, tone] = &mut self.middle[index];
        bias.offset = (1.0 + bias.offset) / 2.0;
        let eq = bias.offset * settings.eq;
        let mut driven = double(x * settings.drive, bias.skew);
        driven -= lowpass(bass, driven, eq) * cut;
        lowpass(tone, driven, eq)
    }

    #[inline]
    pub fn power(&mut self, x: f64, bias: &mut Bias, settings: &BassSettings) -> f64 {
        bias.relax();
        let driven = power(x * settings.drive, bias.skew);
        let filtered = lowpass(&mut self.power_low, driven, bias.offset * settings.eq);
        let eq = bias.offset * settings.speaker_eq;
        let mut out = self
            .speaker
            .bleed(filtered, eq, settings.bleed, &settings.taps);
        out += self.speaker.bass(out, eq) * settings.fill;
        (out * settings.output).sin()
    }
}

#[derive(Debug)]
pub struct ComboSettings {
    pub drive: f64,
    pub trim: f64,
    pub eq: f64,
    pub skew_level: f64,
}

/// LilAmp and the right path of CrickBass.
#[derive(Debug, Default)]
pub struct Combo {
    previous: f64,
    stages: [[f64; 2]; 2],
    averages: [[f64; 3]; 2],
    phase: usize,
    power_low: f64,
}

impl Combo {
    #[inline]
    pub fn release(&mut self, decay: Decay, eq: f64) {
        let keep = decay.feedback(eq);
        for stage in &mut self.stages {
            stage[0] *= keep;
            stage[1] *= keep;
        }
        self.power_low *= keep;
    }

    #[inline]
    fn stage([bass, tone]: &mut [f64; 2], mut x: f64, bias: Bias, eq: f64) -> f64 {
        x -= lowpass(bass, x, eq);
        lowpass(tone, single(x, bias.skew), eq)
    }

    #[inline]
    pub fn input(&mut self, x: f64, bias: &mut Bias, settings: &ComboSettings) -> f64 {
        bias.skew = skew(&mut self.previous, x) * settings.skew_level;
        let driven = x * settings.trim * settings.drive;
        bias.offset = offset(driven, settings.eq);
        Self::stage(
            &mut self.stages[0],
            driven,
            *bias,
            bias.offset * settings.eq,
        )
    }

    #[inline]
    pub fn preamp(&mut self, x: f64, bias: &mut Bias, settings: &ComboSettings) -> f64 {
        bias.offset = (1.0 + bias.offset) / 2.0;
        let driven = Self::stage(
            &mut self.stages[1],
            x * settings.drive,
            *bias,
            bias.offset * settings.eq,
        );
        let [a, b, c] = self.averages[self.phase];
        self.averages[self.phase] = [driven, a, b];
        self.phase ^= 1;
        (driven + a + b + c) / 4.0
    }

    #[inline]
    pub fn power(&mut self, x: f64, bias: Bias, settings: &ComboSettings) -> f64 {
        let driven = x * settings.drive;
        let clipped = rectify(driven, 0.0, bend(driven.abs() + bias.skew));
        lowpass(&mut self.power_low, clipped, settings.eq)
    }
}

/// Damping for very slow filters after a sustained drop in input level.
/// Quiet channels keep their signal and the first 2,048 frames of decay.
#[derive(Debug, Clone, Copy)]
pub struct Decay(f64);

impl Decay {
    const SLOW: f64 = 1. / 512.;

    /// Use the smallest unmodulated coefficient for the early exit.
    /// Keep counting on faster settings so changing a control while
    /// the input stays quiet cannot restart the hold.
    #[inline]
    pub fn after_quiet(
        wait: &mut crate::stages::SilentFrames,
        input: f64,
        slowest: f64,
    ) -> Option<Self> {
        const QUIET: f64 = 1. / 1024.;
        if wait.advance_while(input.abs() < QUIET) == 0 || slowest >= Self::SLOW {
            return None;
        }
        let depth = 1. - input.abs() / QUIET;
        Some(Self(depth * depth / 80.))
    }

    /// Fade out the extra damping as the coefficient approaches 1/512.
    /// Faster filters already lose about 35 dB over the initial hold.
    #[inline]
    pub fn feedback(self, eq: f64) -> f64 {
        let depth = (1. - eq / Self::SLOW).max(0.);
        1. - self.0 * depth * depth
    }

    #[inline]
    pub fn valves(self, valves: &mut [Valve], eq: f64) {
        let keep = self.feedback(eq);
        if keep < 1. {
            for valve in valves {
                valve.low *= keep;
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct Valve {
    low: f64,
    previous: f64,
}

impl Valve {
    #[inline]
    pub fn process(
        &mut self,
        x: f64,
        (gain, cut): (f64, f64),
        eq: f64,
        shape: impl FnOnce(f64) -> f64,
    ) -> f64 {
        let mut driven = x * gain;
        driven -= lowpass(&mut self.low, driven, eq) * cut;
        let clipped = shape(driven);
        clipped + mem::replace(&mut self.previous, clipped)
    }
}

pub fn drives<const N: usize>(mut gain: f64, mut cut: f64, trim: f64) -> [(f64, f64); N] {
    let decay = 1.0 - trim * trim;
    std::array::from_fn(|_| {
        cut *= decay;
        let stage = (gain, cut);
        gain = (gain * 7.0 + 1.0) / 8.0;
        stage
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cabinet_taps_retain_their_age_and_level_across_wrap() {
        use crate::convolution::{History, cabinets};

        const N: usize = cabinets::BASS_AMP.len();
        let mut mono = Cabinet::<N>::default();
        let mut reference = History::<N>::default();
        let mut before = 0.;
        let mut after = 0.;
        for i in 0..(4 * N + 1) {
            let t = i as f64;
            let input = (t * 0.21).sin();
            let taps = &cabinets::BASS_AMP[..[N, 0, 3, N - 1][i % 4]];
            let driven = (input + mem::replace(&mut before, input)) / 3.;
            let colored = reference.color(driven, 1., taps);
            let expected = (colored + mem::replace(&mut after, colored)) / 3. / 4.;
            assert_eq!(mono.color(input, taps), expected);
        }
    }

    #[test]
    fn bass_pair_keeps_the_extra_combo_tap_through_wrap() {
        use crate::convolution::cabinets::{BASS_AMP, SMALL_COMBO};
        let mut pair = BassCabinets::default();
        let mut bass = Cabinet::<{ BASS_AMP.len() }>::default();
        let mut combo = Cabinet::<{ SMALL_COMBO.len() }>::default();
        for i in 0..4 * SMALL_COMBO.len() {
            let t = i as f64;
            let input = [(t * 0.27).sin(), (t * 0.11).cos()];
            let expected = [
                bass.color(input[0], BASS_AMP),
                combo.color(input[1], SMALL_COMBO),
            ];
            assert_eq!(
                pair.color(input).map(f64::to_bits),
                expected.map(f64::to_bits)
            );
        }
    }

    #[test]
    fn four_cabinet_returns_match_single_ticks_at_both_clock_phases() {
        use crate::convolution::cabinets::VINTAGE;
        #[derive(Default)]
        struct Probe;
        impl Model for Probe {
            type Settings = f64;
            const RESPONSE: &'static [Tap] = VINTAGE;
            const VARIATION: [f64; 2] = [0.05, 0.04];
            fn tune(&mut self, _rate: f64, p: &[f32; 4]) -> f64 {
                f64::from(p[0])
            }
            fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], gain: &mut f64) -> [f64; 2] {
                std::array::from_fn(|ch| dry[ch] * *gain + random[ch] * 0.025)
            }
        }
        let mut grouped = Chain::<Probe, { VINTAGE.len() }>::default();
        let mut scalar = Chain::<Probe, { VINTAGE.len() }>::default();
        for block in 0..48 {
            let precision = if block % 3 == 0 {
                Precision::Single
            } else {
                Precision::Double
            };
            // Each block has odd length. The second run starts midway
            // through a pair and the third crosses a convolution group.
            let spans = if block % 4 < 2 {
                [1, 4, 7, 1, 1, 1, 1, 1]
            } else {
                [1, 1, 1, 1, 1, 1, 1, 10]
            };
            let runs = spans.map(|len| TickRun {
                controls: [
                    0.75,
                    len as f32 / 9.,
                    len as f32 / 10.,
                    if len == 1 { 1. } else { 0.6 },
                ],
                len,
                changed: true,
            });
            let mut l: [f64; 17] = std::array::from_fn(|i| ((block * 17 + i) as f64 * 0.03).sin());
            let mut r = l.map(|x| -x);
            let (mut a, mut b) = (l, r);
            grouped.process(precision, 96_000., &runs, &mut l, &mut r);
            let mut i = 0;
            for run in &runs {
                for _ in 0..run.len {
                    scalar.render(
                        precision,
                        96_000.,
                        &run.controls,
                        &mut a[i..=i],
                        &mut b[i..=i],
                    );
                    i += 1;
                }
            }
            assert_eq!(l.map(f64::to_bits), a.map(f64::to_bits));
            assert_eq!(r.map(f64::to_bits), b.map(f64::to_bits));
        }
    }

    #[test]
    fn saturated_bend_keeps_the_rounded_endpoint() {
        for x in [
            -3.,
            -0.,
            0.,
            LIMIT.next_down(),
            LIMIT,
            LIMIT.next_up(),
            2.,
            f64::MAX,
        ] {
            assert_eq!(bend(x).to_bits(), (x.min(LIMIT).sin() * LIMIT).to_bits());
        }
    }

    #[test]
    fn quiet_decay_spares_the_initial_tail_and_fast_filters() {
        use crate::stages::{HISTORY_FRAMES, SilentFrames};
        let mut wait = SilentFrames::default();
        let slow = 0.00004;
        for _ in 0..HISTORY_FRAMES {
            assert!(Decay::after_quiet(&mut wait, 1e-7, slow).is_none());
        }
        let decay = Decay::after_quiet(&mut wait, 1e-7, slow).unwrap();
        let keep = decay.feedback(slow);
        assert!(keep > 79. / 80. && keep < 1.);
        assert_eq!(decay.feedback(1. / 512.), 1.);
        assert_eq!(decay.feedback(0.2), 1.);
        assert!(Decay::after_quiet(&mut wait, 0., 0.2).is_none());
        let full = Decay::after_quiet(&mut wait, 0., slow).unwrap();
        assert!(full.feedback(slow) < decay.feedback(slow));
        assert!(Decay::after_quiet(&mut wait, -1. / 1024., slow).is_none());
        assert!(Decay::after_quiet(&mut wait, 0., slow).is_none());
    }

    #[test]
    fn cabinet_and_preamp_preserve_headroom_and_polarity() {
        for sign in [-1., 1.] {
            for x in [0.125, 1., 1.75, 2.] {
                assert_eq!(cabinet_send(sign * x), sign * x);
            }
            let mut prior = 2.;
            for x in [2.00001, 3., 8., 256., f64::from(f32::MAX)] {
                let send = cabinet_send(sign * x) * sign;
                assert!(send >= prior && send <= 2.5);
                prior = send;
            }
        }
        for x in [0.125, 1., 2., 4., 8.] {
            assert_eq!(preamp_input([x, -x]), [x, -x]);
        }
        assert_eq!(preamp_input([16., -16.]), [12., -12.]);
    }

    #[test]
    fn cabinet_return_after_a_muted_overload_stays_within_the_driven_range() {
        use crate::convolution::cabinets::HP_STACK;
        let mut pair = Cabinets::<{ HP_STACK.len() }>::default();
        pair.configure(44_100.);
        let mut mix = Mix {
            response: HP_STACK,
            variation: [0.; 2],
            output: 0.,
            wet: 0.,
        };
        for _ in 0..132 {
            assert_eq!(
                pair.process([65536., -65536.], [0.; 2], [0.; 2], &mix),
                [0.; 2]
            );
        }
        mix.output = 1.;
        mix.wet = 1.;
        let mut peak = 0f64;
        for _ in 0..HP_STACK.len() + 3 {
            let [left, right] = pair.process([0.; 2], [0.; 2], [0.; 2], &mix);
            assert_eq!(left, -right);
            peak = peak.max(left.abs());
        }
        assert!((1.0..5.).contains(&peak), "cabinet return {peak}");
        assert_eq!(pair.process([0.; 2], [0.; 2], [0.; 2], &mix), [0.; 2]);
    }

    #[test]
    fn power_tone_opens_over_eight_milliseconds_at_any_host_rate() {
        for rate in [44_100., 48_000., 88_200., 96_000., 132_300., 192_000.] {
            let mut tone = Tone::default();
            let full = 22_050. / rate;
            assert_eq!(tone.lowpass(1., rate), full);
            assert_eq!(tone.lowpass(0., rate), 0.);
            let frames = rate * 0.008;
            for i in 1..=(frames.ceil() as usize + 1) {
                let expected = full * (i as f64 / frames).min(1.);
                assert!((tone.lowpass(1., rate) - expected).abs() < 1e-12);
            }
            assert_eq!(tone.lowpass(0.5, rate), 0.5 * full);
        }
    }

    #[test]
    fn every_speaker_tap_preserves_the_original_mean_impulse_response() {
        for offset in 0..128 {
            // Record the age read by the original C++ code, including
            // the second write to the mirror of zero. Both phases are
            // warm before the measurement starts.
            let mut original = [[0usize; 257]; 2];
            let mut counts = [0usize; 257];
            for frame in 0..516 {
                let line = &mut original[frame % 2];
                let cursor = (129 - frame % 129) % 129;
                line[cursor] = frame;
                line[cursor + 128] = frame;
                if frame >= 258 {
                    counts[frame - line[cursor + offset]] += 1;
                }
            }
            let mut delay = Reflections::default();
            for (age, frames) in counts.into_iter().enumerate() {
                let response = delay.reflect(f64::from(age == 0), &[Reflection::new(offset)]);
                let expected = frames as f64 / 258.;
                assert!(
                    (response - expected).abs() < 1e-15,
                    "offset {offset}, age {age}"
                );
            }
        }
    }

    #[test]
    fn speaker_impulses_repeat_at_every_cursor_position() {
        let mut delay = Reflections::default();
        let taps = [26, 31, 127].map(Reflection::new);
        let mut previous = [0.; 257];
        for frame in 0..256 {
            let mut current = [0.; 257];
            for (age, sample) in current.iter_mut().enumerate() {
                *sample = delay.reflect(f64::from(age == 0), &taps);
            }
            if frame != 0 {
                assert_eq!(current, previous);
            }
            previous = current;
        }
    }

    #[test]
    fn valve_drive_relaxes_and_cut_decays_before_each_stage() {
        assert_eq!(drives::<2>(0.5, 1.0, 0.5), [(0.5, 0.75), (0.5625, 0.5625)]);
    }
}
