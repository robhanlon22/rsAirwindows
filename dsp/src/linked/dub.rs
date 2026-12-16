//! DubCenter runs one bass path on the sum. DubSub runs one on each
//! side. Both keep the distorted high band in stereo.
use crate::{
    bass::resonance::{Octave, Oscillator, highpass},
    math,
};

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

#[derive(Debug, Default, Clone, Copy)]
pub struct BassFrame {
    bass: f64,
    sub: f64,
}

#[derive(Debug, Default)]
pub struct Bass {
    oscillator: Oscillator,
    octave: Octave,
    input: [f64; 22],
    bass: [f64; 3],
    bass_output: [f64; 2],
    sub_input: [f64; 1],
    sub: [f64; 3],
    sub_output: [f64; 1],
    previous: BassFrame,
}

impl Bass {
    pub fn process(
        &mut self,
        low: f64,
        sidechain: f64,
        seed: u32,
        settings: &Settings,
    ) -> BassFrame {
        let excitation = self.oscillator.advance(
            sidechain,
            seed,
            self.input
                .iter_mut()
                .chain(&mut self.bass)
                .chain(&mut self.bass_output)
                .chain(&mut self.sub_input)
                .chain(&mut self.sub)
                .chain(&mut self.sub_output),
        );
        self.octave.track(low);
        let input = highpass(low, &mut self.input, settings.bass.cutoff);
        let Some(excitation) = excitation else {
            return BassFrame::default();
        };
        let bass = excitation.resonate(
            &mut self.bass,
            input * settings.bass.gain,
            settings.bass.frequency,
        );
        let bass = highpass(bass, &mut self.bass_output, settings.bass.cutoff);
        let octave = self
            .octave
            .rectify(highpass(bass, &mut self.sub_input, settings.sub.cutoff));
        let sub = excitation.resonate(
            &mut self.sub,
            octave * settings.sub.gain,
            settings.sub.frequency,
        );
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
    fn first_sample_primes_the_low_filters_but_skips_the_resonators() {
        let settings = Settings::new(&[0.5; 10], 44100.0);
        let mut bass = Bass::default();
        let first = bass.process(-0.5, 1.0, 0, &settings);
        assert_eq!([first.bass, first.sub], [0.0; 2]);
        assert_ne!(bass.input[21], 0.0);
        assert_eq!(bass.bass, [0.0; 3]);
        let next = bass.process(0.5, 1.0, 0, &settings);
        assert_eq!(bass.octave.rectify(1.), 1.);
        assert!(next.bass > 0.0 && next.sub > 0.0);
        assert_ne!(bass.bass[0], 0.0);
        assert_eq!(bass.bass[1..], [0.0; 2]);
    }
}
