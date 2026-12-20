//! ConsoleMC and ConsoleMD split treble and bass with Pear filters,
//! then add a sample-rate-spaced FIR peak to the middle band.
use super::{curve, strip::LinearControl};
use crate::{
    bit_shift, clip, math,
    pear::{Pole, Tuning},
    ramp::Ramp,
    slew,
};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// ConsoleMC and ConsoleMD share a decoder, a slew limit and a master
/// gain applied before and after each stage.
#[derive(Debug, Default)]
pub struct Master {
    gain: LinearControl,
    previous: [f64; 2],
    threshold: f64,
}

impl Master {
    pub fn prepare(&mut self, master: f32, scale: f64) {
        self.gain.set(f64::from(master.sqrt()));
        self.threshold = 0.5171104 / scale;
    }

    pub fn process(&mut self, input: [f64; 2], ramp: Ramp) -> [f64; 2] {
        let gain = self.gain.at(ramp);
        self.previous = std::array::from_fn(|i| {
            let decoded = curve::seven_buss(input[i] * gain) * gain;
            // Measure against the previous output before clamping the
            // reference used for this sample's cosine limit.
            let change = decoded - self.previous[i];
            let reference = self.previous[i].clamp(-1.0, 1.0);
            slew::limit(decoded, reference, change, self.threshold * reference.cos())
        });
        self.previous.map(|x| x * gain)
    }
}

/// ConsoleLA uses the same shelf control law with a different waveshaper.
pub fn shelf(control: f64) -> f64 {
    let gain = control * 6.0 - 3.0;
    if gain < 0.0 { gain / 3.0 } else { gain }
}

fn shape(mut x: f64, amount: f64, boosts: [f64; 3]) -> f64 {
    if amount < 0.0 {
        x = x.clamp(-1.0, 1.0);
        let wet = (-amount).min(1.0);
        let cut = if x > 0.0 {
            1.0 - x.cos()
        } else {
            -1.0 + (-x).cos()
        };
        return x * (1.0 - wet) + cut * wet.sin();
    }
    for (i, boost) in boosts.into_iter().enumerate() {
        let wet = (amount - i as f64).min(1.0);
        if wet <= 0.0 {
            break;
        }
        x = x * (1.0 - wet) + (x * FRAC_PI_2).sin() * wet * boost;
    }
    x
}

/// ConsoleLA has a different treble split but the same five-pole bass split.
#[derive(Debug, Default)]
pub struct BassSplit([Pole; 5]);

impl BassSplit {
    #[inline]
    pub fn process(&mut self, mut low: f64, frequency: Tuning) -> f64 {
        for pole in &mut self.0 {
            low = frequency.apply(pole, low);
        }
        low
    }
}

#[derive(Debug, Default)]
struct Splitter {
    treble: [Pole; 4],
    bass: BassSplit,
}
impl Splitter {
    fn split(&mut self, input: f64, high: Tuning, low: Tuning) -> [f64; 3] {
        let mut body = input;
        for pole in &mut self.treble {
            body = high.apply(pole, body);
        }
        let bass = self.bass.process(body, low);
        [input - body, body - bass, bass]
    }
}

const TAPS: usize = 64;

#[derive(Debug)]
struct MidPeak {
    history: crate::delay::FirHistory,
    taps: [f64; TAPS],
    length: usize,
    frequency: f64,
    amount: f64,
}

impl Default for MidPeak {
    fn default() -> Self {
        Self {
            history: crate::delay::FirHistory::default(),
            taps: [0.0; TAPS],
            length: 0,
            frequency: 0.0,
            amount: 0.0,
        }
    }
}

impl MidPeak {
    fn tune(&mut self, frequency: f64, amount: f64) {
        let frequency = (frequency + 0.16).powf(3.0);
        let amount = amount.powf(2.0);
        if frequency == self.frequency && amount == self.amount {
            return;
        }
        self.frequency = frequency;
        self.amount = amount;
        self.length = (amount * 63.0 + 1.0) as usize;
        for (index, tap) in self.taps[..self.length].iter_mut().enumerate() {
            let phase = index as f64 * frequency;
            let weight = if phase < FRAC_PI_4 {
                (phase * 4.0).sin()
            } else {
                phase.cos()
            };
            let window = ((self.length - index) as f64 / self.length as f64 * FRAC_PI_2).sin();
            *tap = weight * frequency * window;
        }
    }

    #[inline]
    fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let peak = self
            .history
            .process(input, &self.taps[1..self.length.max(1)]);
        let dry = (1.5 - self.amount).min(1.0);
        std::array::from_fn(|i| peak[i] * self.amount + input[i] * dry)
    }
}

#[derive(Debug, Default)]
pub struct Strip {
    pan: crate::ramp::Gains<2>,
    splitters: [Splitter; 2],
    mid: MidPeak,
    bass: LinearControl,
    fader: LinearControl,
}

#[derive(Debug)]
pub struct Settings {
    treble_frequency: Tuning,
    bass_frequency: Tuning,
    treble: f64,
    pan: [f64; 2],
}

impl Settings {
    pub fn treble(&self, input: [f64; 2]) -> [f64; 2] {
        input.map(|x| shape(x, self.treble, [1.0; 3]))
    }

    pub fn mix(&self, treble: [f64; 2], mid: [f64; 2], bass: [f64; 2]) -> [f64; 2] {
        mix(treble, mid, bass, self.pan)
    }
}

fn mix(treble: [f64; 2], mid: [f64; 2], bass: [f64; 2], pan: [f64; 2]) -> [f64; 2] {
    std::array::from_fn(|ch| clip::sine((bass[ch] + mid[ch] + treble[ch]) * pan[ch]))
}

impl Strip {
    pub fn mix(
        &mut self,
        treble: [f64; 2],
        mid: [f64; 2],
        bass: [f64; 2],
        settings: &Settings,
        rate: f64,
    ) -> [f64; 2] {
        let pan = self.pan.follow(settings.pan, rate);
        mix(treble, mid, bass, pan)
    }

    pub fn prepare(&mut self, rate: f64, params: &[f32; 6]) -> Settings {
        let [treble, frequency, amount, bass, pan, fader] = *params;
        self.mid.tune(f64::from(frequency), f64::from(amount));
        self.bass.set(shelf(f64::from(bass)));
        self.fader.set(f64::from(fader) * 2.0);
        let scale = math::scale(rate);
        self.mid.history.prepare(scale);
        Settings {
            treble_frequency: Tuning::new(0.853, rate),
            bass_frequency: Tuning::new(0.026912, rate),
            treble: shelf(f64::from(treble)),
            pan: bit_shift::pan(0, pan),
        }
    }

    /// Return raw treble for the variant-specific smoothing around its shaper.
    #[inline]
    pub fn split(&mut self, input: [f64; 2], ramp: Ramp, settings: &Settings) -> [[f64; 2]; 3] {
        let gain = self.fader.at(ramp);
        let bass = self.bass.at(ramp);
        let [tl, ml, bl] = self.splitters[0].split(
            input[0] * gain,
            settings.treble_frequency,
            settings.bass_frequency,
        );
        let [tr, mr, br] = self.splitters[1].split(
            input[1] * gain,
            settings.treble_frequency,
            settings.bass_frequency,
        );
        let mid = self.mid.process([ml, mr]);
        let bass = [bl, br].map(|x| shape(x.clamp(-1.0, 1.0), bass, [1.6, 1.4, 1.2]));
        [[tl, tr], mid, bass]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabling_the_longest_mid_filter_recalls_dry_history_across_wrap() {
        let mut peak = MidPeak::default();
        peak.tune(0.5, 0.0);
        peak.history.prepare(3.);
        for _ in 0..511 {
            peak.process([0.0; 2]);
        }
        peak.process([1.0, 0.0]);
        for _ in 1..189 {
            peak.process([0.0; 2]);
        }
        peak.tune(0.5, 1.0);
        let expected = peak.taps[63];
        assert_ne!(expected, 0.0);
        assert_eq!(peak.process([0.0; 2]), [expected, 0.0]);
    }
}
