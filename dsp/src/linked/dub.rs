//! DubCenter runs one bass path on the sum. DubSub runs one on each
//! side. Both keep the distorted high band in stereo.
use crate::{clip, math, noise};

#[derive(Debug)]
pub struct Settings {
    grind: Drive,
    crossover: f64,
    bass: Voice,
    sub: Voice,
    output: [f64; 3],
    wet: f64,
}

impl Settings {
    pub fn new(params: &[f32; 10], rate: f64) -> Self {
        let [
            grind,
            high_out,
            cutoff,
            bass_drive,
            bass_voice,
            bass_out,
            sub_drive,
            sub_voice,
            sub_out,
            wet,
        ] = params.map(f64::from);
        let scale = math::scale(rate);
        Self {
            grind: Drive::new(grind),
            crossover: (cutoff * 0.33 + 0.1) / scale,
            bass: Voice::new(bass_drive, bass_voice, scale),
            sub: Voice::new(sub_drive, sub_voice, scale),
            output: [high_out, bass_out, sub_out].map(|gain| gain * 2.0 - 1.0),
            wet,
        }
    }

    pub fn mix(&self, dry: [f64; 2], high: [f64; 2], low: [BassFrame; 2]) -> [f64; 2] {
        let [grind, bass, sub] = self.output;
        let frame =
            std::array::from_fn(|i| high[i] * grind + low[i].bass * bass + low[i].sub * sub);
        math::mix(dry, frame, self.wet)
    }
}

#[derive(Debug)]
struct Drive {
    stages: usize,
    remainder: f64,
}

impl Drive {
    const STEP: f64 = 0.6;

    fn new(grind: f64) -> Self {
        let mut remainder = (grind * 3.0).powf(2.0);
        let mut stages = 0;
        while remainder > Self::STEP {
            remainder -= Self::STEP;
            stages += 1;
        }
        Self { stages, remainder }
    }

    fn stage(input: f64, amount: f64) -> f64 {
        let level = input.abs() * amount;
        (input - input * level * level) * (1.0 + amount)
    }

    fn process(&self, input: f64) -> f64 {
        let mut sample = input.clamp(-1.0, 1.0);
        for _ in 0..self.stages {
            sample = Self::stage(sample, Self::STEP);
        }
        Self::stage(sample, self.remainder)
    }
}

fn highpass(mut sample: f64, history: &mut [f64], cutoff: f64) -> f64 {
    for low in history {
        *low = *low * (1.0 - cutoff) + sample * cutoff;
        sample -= *low;
    }
    sample
}

#[derive(Debug, Default)]
pub struct Crossover {
    banks: [[[f64; 3]; 2]; 2],
    active: usize,
}

impl Crossover {
    /// Split before clipping. Only the highs feed the grind stages.
    pub fn split(&mut self, dry: [f64; 2], settings: &Settings) -> ([f64; 2], [f64; 2]) {
        let bank = &mut self.banks[self.active];
        self.active ^= 1;
        let high: [f64; 2] =
            std::array::from_fn(|i| highpass(dry[i], &mut bank[i], settings.crossover));
        let low = std::array::from_fn(|i| dry[i] - high[i]);
        (high.map(|x| settings.grind.process(x)), low)
    }
}

#[derive(Debug)]
struct Voice {
    gain: f64,
    frequency: f64,
    cutoff: f64,
}

impl Voice {
    fn new(drive: f64, voicing: f64, scale: f64) -> Self {
        let frequency = (voicing * 0.1 + 0.0001) / scale;
        Self {
            gain: drive * 0.1,
            frequency,
            cutoff: frequency / 44.1,
        }
    }
}

#[derive(Debug, Default)]
struct Octave {
    was_negative: bool,
    positive: bool,
}

impl Octave {
    fn track(&mut self, low: f64) {
        if low > 0.0 && self.was_negative {
            self.positive = !self.positive;
        }
        self.was_negative = low <= 0.0;
    }

    fn rectify(&self, input: f64) -> f64 {
        if self.positive {
            input.abs()
        } else {
            -input.abs()
        }
    }
}

#[derive(Debug, Default)]
struct Resonator([f64; 3]);

impl Resonator {
    fn process(
        &mut self,
        input: f64,
        voice: &Voice,
        active: usize,
        spread: f64,
        decay: f64,
    ) -> f64 {
        self.0[active] += input * voice.gain;
        math::cubic_feedback(&mut self.0[active], voice.frequency);
        let mut weights = [spread / 2.0; 3];
        weights[active] = 1.0 - spread;
        let [a, b, c] = weights;
        let mixed = a * self.0[0] + b * self.0[1] + c * self.0[2];
        // At minimum voicing the cubic damping nearly vanishes. Keep the
        // resonator bounded before it excites the octave below it.
        let limited = clip::soft_limit(mixed, 2.0);
        let signal = (limited.abs() - decay).max(0.0).copysign(limited);
        self.0[active] = signal;
        signal
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct BassFrame {
    bass: f64,
    sub: f64,
}

#[derive(Debug)]
pub struct Bass {
    gate: f64,
    octave: Octave,
    input: [f64; 22],
    next: Option<usize>,
    bass: Resonator,
    bass_output: [f64; 2],
    sub_input: [f64; 1],
    sub: Resonator,
    sub_output: [f64; 1],
    previous: BassFrame,
}

impl Default for Bass {
    fn default() -> Self {
        Self {
            gate: 1.0,
            octave: Default::default(),
            input: [0.0; 22],
            next: None,
            bass: Default::default(),
            bass_output: [0.0; 2],
            sub_input: [0.0],
            sub: Default::default(),
            sub_output: [0.0],
            previous: Default::default(),
        }
    }
}

impl Bass {
    /// A closed gate used to leave the slowest filter memories feeding
    /// both voices long after the note. Fade all phases together during
    /// the second half of the gate's release, starting with zero slope.
    fn track_gate(&mut self, sidechain: f64) {
        self.gate = (self.gate + sidechain.abs() - 0.001).clamp(0.0, 1.0);
        if self.gate >= 0.5 {
            return;
        }
        let depth = 1.0 - 2.0 * self.gate;
        let keep = 1.0 - depth * depth / 128.0;
        for value in self
            .input
            .iter_mut()
            .chain(&mut self.bass.0)
            .chain(&mut self.bass_output)
            .chain(&mut self.sub_input)
            .chain(&mut self.sub.0)
            .chain(&mut self.sub_output)
        {
            *value = noise::flush_tiny(*value * keep);
        }
    }

    pub fn process(
        &mut self,
        low: f64,
        sidechain: f64,
        seed: u32,
        settings: &Settings,
    ) -> BassFrame {
        self.track_gate(sidechain);
        self.octave.track(low);
        let input = highpass(low, &mut self.input, settings.bass.cutoff);
        // Original bflip starts at zero. The first sample primes the gate,
        // crossover and octave detector before the first resonator runs.
        let Some(active) = self.next else {
            self.next = Some(0);
            return BassFrame::default();
        };
        self.next = Some((active + 1) % 3);
        let decay = (1.0 - self.gate) * 1e-5;
        let spread = f64::from(seed) / noise::UINT_MAX * 0.111;
        let bass = self
            .bass
            .process(input, &settings.bass, active, spread, decay);
        let bass = highpass(bass, &mut self.bass_output, settings.bass.cutoff);
        let octave = self
            .octave
            .rectify(highpass(bass, &mut self.sub_input, settings.sub.cutoff));
        let sub = self
            .sub
            .process(octave, &settings.sub, active, spread, decay);
        let sub = highpass(sub, &mut self.sub_output, settings.sub.cutoff);
        let previous = std::mem::replace(&mut self.previous, BassFrame { bass, sub });
        BassFrame {
            bass: bass + previous.bass,
            sub: sub + previous.sub,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_crossings_divide_the_low_band_by_two() {
        let mut octave = Octave::default();
        let signs = [1.0, 0.0, 1.0, -1.0, 1.0].map(|low| {
            octave.track(low);
            octave.rectify(-1.0)
        });
        assert_eq!(signs, [-1.0, -1.0, 1.0, 1.0, -1.0]);
    }

    #[test]
    fn first_sample_primes_the_low_filters_but_skips_the_resonators() {
        let settings = Settings::new(&[0.5; 10], 44100.0);
        let mut bass = Bass::default();
        let first = bass.process(-0.5, 1.0, 0, &settings);
        assert_eq!([first.bass, first.sub], [0.0; 2]);
        assert!(bass.octave.was_negative);
        assert_ne!(bass.input[21], 0.0);
        assert_eq!(bass.bass.0, [0.0; 3]);
        let next = bass.process(0.5, 1.0, 0, &settings);
        assert!(next.bass > 0.0 && next.sub > 0.0);
        assert_ne!(bass.bass.0[0], 0.0);
        assert_eq!(bass.bass.0[1..], [0.0; 2]);
    }
}
