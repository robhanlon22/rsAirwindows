//! Shared stages in the cabinet and amplifier models. The processors decide
//! where to filter, where to clip and how much low end to feed back.
#![expect(
    clippy::approx_constant,
    reason = "These rounded limits set the original transfer curves"
)]

use std::mem;

use crate::{
    convolution::{History, Tap},
    math, noise,
    resample::Smoothed,
};

pub use crate::clip::SINE_LIMIT as LIMIT;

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

#[derive(Debug, Default)]
pub struct Cabinet<const N: usize> {
    history: History<N>,
    before: f64,
    after: f64,
}

impl<const N: usize> Cabinet<N> {
    pub fn color(&mut self, input: f64, response: &[Tap]) -> f64 {
        let driven = (input + mem::replace(&mut self.before, input)) / 3.0;
        let colored = self.history.color(driven, 1.0, response);
        (colored + mem::replace(&mut self.after, colored)) / 3.0 / 4.0
    }
}

/// The stereo amps blend the input before the cabinet and again at
/// the output. Only the cabinet return needs rate conversion. Sampling
/// the final dry path at the cabinet rate would skip host frames.
#[derive(Debug, Default)]
pub struct Cabinets<const N: usize> {
    pair: [Cabinet<N>; 2],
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

impl<const N: usize> Cabinets<N> {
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
            let input = math::mix(dry, driven, mix.wet);
            let frame = std::array::from_fn(|ch| {
                let colored = self.pair[ch].color(input[ch], mix.response);
                let weight = random[ch] * mix.variation[ch];
                let blended = colored * (1.0 - weight) + self.previous[ch] * weight;
                self.previous[ch] = colored;
                blended * mix.output
            });
            self.interpolation.push(frame);
        }
        let direct = dry.map(|sample| sample * mix.output);
        math::mix(direct, self.interpolation.frame(), mix.wet)
    }
}

pub fn randomize(previous: &mut f64, signal: f64, weight: f64, output: f64) -> f64 {
    *previous = (signal * (1.0 - weight) + *previous * weight) * output;
    *previous
}

pub fn lowpass(history: &mut f64, signal: f64, amount: f64) -> f64 {
    *history = math::one_pole(*history, signal, amount);
    *history
}

pub fn geometry(rate: f64) -> [usize; 3] {
    let diagonal = ((0.000861678 * rate) as usize).min(127);
    let side = (diagonal as f64 / std::f64::consts::SQRT_2) as usize;
    [usize::midpoint(side, diagonal), side, diagonal]
}

#[derive(Debug)]
struct Reflections {
    lines: [[f64; 128]; 2],
    cursor: usize,
    phase: usize,
}

impl Default for Reflections {
    fn default() -> Self {
        Self {
            lines: [[0.0; 128]; 2],
            cursor: 0,
            phase: 0,
        }
    }
}

impl Reflections {
    fn reflect<const TAPS: usize>(&mut self, input: f64, offsets: [usize; TAPS]) -> f64 {
        // The two phases share a 129-step countdown. Cursor 128
        // writes the mirror of slot zero. All taps are at most 127,
        // so folding the mirror preserves both writes to that slot.
        let line = &mut self.lines[self.phase];
        let i = self.cursor;
        line[i % line.len()] = input;
        self.cursor = i.checked_sub(1).unwrap_or(128);
        self.phase ^= 1;
        offsets
            .into_iter()
            .map(|tap| line[(i + tap) % line.len()])
            .sum()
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
    pub fn bleed<const TAPS: usize>(
        &mut self,
        signal: f64,
        eq: f64,
        amount: f64,
        offsets: [usize; TAPS],
    ) -> f64 {
        let send = lowpass(&mut self.send, signal, eq);
        let reflected = self.delay.reflect(send, offsets);
        signal + lowpass(&mut self.returned, reflected, eq) * amount
    }

    pub fn bass(&mut self, signal: f64, eq: f64) -> f64 {
        lowpass(&mut self.bass, signal, eq)
    }
}

pub fn saturate(signal: f64, gain: f64) -> f64 {
    let wet = (signal * gain).abs().min(LIMIT).sin();
    if signal > 0.0 { wet } else { -wet }
}

pub fn skew(previous: &mut f64, signal: f64) -> f64 {
    let change = signal - mem::replace(previous, signal);
    let magnitude = change.abs().min(3.1415926).sin();
    (if change > 0.0 { magnitude } else { -magnitude }) * signal
}

pub fn offset(signal: f64, eq: f64) -> f64 {
    (1.0 - eq + signal.abs() * eq).clamp(0.0, 1.0)
}

fn bend(x: f64) -> f64 {
    x.min(LIMIT).sin() * LIMIT
}

fn rectify(x: f64, skew: f64, bent: f64) -> f64 {
    let dry = x * (-0.57079633 + skew);
    let wet = bent * (LIMIT + skew);
    if x > 0.0 { dry + wet } else { dry - wet }
}

pub fn single(x: f64, skew: f64) -> f64 {
    rectify(x, skew, bend(x.abs() + skew) + skew)
}

pub fn double(x: f64, skew: f64) -> f64 {
    rectify(x, skew, bend(bend(x.abs() + skew) + skew))
}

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
    pub taps: [usize; 3],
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
    pub fn input(&mut self, x: f64, bias: &mut Bias, trim: f64) -> f64 {
        let amount = skew(&mut self.previous, x);
        bias.skew = (amount + amount * trim) / 2.0;
        x * trim
    }

    pub fn preamp(&mut self, x: f64, bias: &mut Bias, settings: &BassSettings) -> f64 {
        let mut driven = x * settings.drive;
        bias.offset = offset(driven, settings.eq);
        let eq = bias.offset * settings.eq;
        driven -= lowpass(&mut self.input_low, driven, eq) * settings.trim;
        let distorted = double(driven, bias.skew);
        distorted - lowpass(&mut self.driven_low, distorted, eq) * settings.trim
    }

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

    pub fn power(&mut self, x: f64, bias: &mut Bias, settings: &BassSettings) -> f64 {
        bias.relax();
        let driven = power(x * settings.drive, bias.skew);
        let filtered = lowpass(&mut self.power_low, driven, bias.offset * settings.eq);
        let eq = bias.offset * settings.speaker_eq;
        let mut out = self
            .speaker
            .bleed(filtered, eq, settings.bleed, settings.taps);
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
    fn stage([bass, tone]: &mut [f64; 2], mut x: f64, bias: Bias, eq: f64) -> f64 {
        x -= lowpass(bass, x, eq);
        lowpass(tone, single(x, bias.skew), eq)
    }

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

    pub fn power(&mut self, x: f64, bias: Bias, settings: &ComboSettings) -> f64 {
        let driven = x * settings.drive;
        let clipped = rectify(driven, 0.0, bend(driven.abs() + bias.skew));
        lowpass(&mut self.power_low, clipped, settings.eq)
    }
}

#[derive(Debug, Default)]
pub struct Valve {
    low: f64,
    previous: f64,
}

impl Valve {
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
    fn all_speaker_taps_match_the_mirrored_lines_over_two_phase_cycles() {
        for tap in 0..=127 {
            let mut delay = Reflections::default();
            let mut original = [[0.; 257]; 2];
            for frame in 0..516 {
                let input = (frame + 1) as f64;
                let line = &mut original[frame % 2];
                let cursor = (129 - frame % 129) % 129;
                line[cursor] = input;
                line[cursor + 128] = input;
                assert_eq!(
                    delay.reflect(input, [tap]),
                    line[cursor + tap],
                    "tap {tap}, frame {frame}"
                );
            }
        }
    }

    #[test]
    fn speaker_reuses_a_phase_only_on_alternate_samples() {
        let mut delay = Reflections::default();
        assert_eq!(delay.reflect(1.0, [0, 2]), 1.0);
        assert_eq!(delay.reflect(2.0, [0, 1]), 2.0);
        assert_eq!(delay.reflect(3.0, [0, 1]), 4.0);
        for _ in 0..126 {
            delay.reflect(0.0, [127]);
        }
        assert_eq!(delay.reflect(4.0, [0]), 4.0);
        assert_eq!(delay.reflect(5.0, [0]), 5.0);
    }

    #[test]
    fn valve_drive_relaxes_and_cut_decays_before_each_stage() {
        assert_eq!(drives::<2>(0.5, 1.0, 0.5), [(0.5, 0.75), (0.5625, 0.5625)]);
    }
}
