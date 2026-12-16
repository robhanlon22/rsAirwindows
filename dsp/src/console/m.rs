//! ConsoleMC and ConsoleMD split treble and bass with Pear filters,
//! then add a sample-rate-spaced FIR peak to the middle band.
use super::{curve, strip::LinearControl};
use crate::{bit_shift, clip, math, pear::Pole, ramp::Ramp, slew};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// ConsoleLA adds this bass signal in Channel and subtracts it in Buss.
/// ConsoleMCBuss subtracts the output from a fourth stage.
#[derive(Debug)]
pub struct SubFilter<const N: usize>([[f64; 2]; N]);

impl<const N: usize> Default for SubFilter<N> {
    fn default() -> Self {
        Self([[0.0; 2]; N])
    }
}

impl<const N: usize> SubFilter<N> {
    pub fn process(&mut self, input: [f64; 2], trim: f64) -> [f64; 2] {
        let mut bass = input.map(|x| x * trim);
        for [left, right] in &mut self.0 {
            bass[0] = math::bass_stage(left, bass[0]);
            bass[1] = math::bass_stage(right, bass[1]);
        }
        bass.map(|sample| sample.clamp(-0.25, 0.25) * 16.0)
    }
}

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
    pub fn process(&mut self, mut low: f64, frequency: f64) -> f64 {
        for pole in &mut self.0 {
            low = pole.process(low, frequency);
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
    fn split(&mut self, input: f64, high: f64, low: f64) -> [f64; 3] {
        let mut body = input;
        for pole in &mut self.treble {
            body = pole.process(body, high);
        }
        let bass = self.bass.process(body, low);
        [input - body, body - bass, bass]
    }
}

const TAPS: usize = 64;
// The last tap reaches back 63 groups of up to three samples.
const HISTORY: usize = TAPS * 3;

#[derive(Debug)]
struct MidPeak {
    history: [[f64; 2]; HISTORY],
    position: usize,
    taps: [f64; TAPS],
    length: usize,
    frequency: f64,
    amount: f64,
}

impl Default for MidPeak {
    fn default() -> Self {
        Self {
            history: [[0.0; 2]; HISTORY],
            position: 0,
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
    fn process(&mut self, input: [f64; 2], spacing: usize) -> [f64; 2] {
        let current = self.position;
        self.history[current] = input;
        self.position = (current + 1) % HISTORY;
        let mut peak = [0.0; 2];
        // Tap zero is always sin(0). At higher rates each remaining tap
        // includes the adjacent, more recent samples in increasing order.
        let weight = match spacing {
            1 => 1.0,
            2 => 0.5,
            _ => 0.333,
        };
        for tap in 1..self.length {
            let start = current + HISTORY - tap * spacing;
            for offset in 0..spacing {
                let frame = self.history[(start + offset) % HISTORY];
                peak[0] += frame[0] * self.taps[tap] * weight;
                peak[1] += frame[1] * self.taps[tap] * weight;
            }
        }
        let dry = (1.5 - self.amount).min(1.0);
        std::array::from_fn(|i| peak[i] * self.amount + input[i] * dry)
    }
}

#[derive(Debug, Default)]
pub struct Strip {
    splitters: [Splitter; 2],
    mid: MidPeak,
    bass: LinearControl,
    fader: LinearControl,
}

#[derive(Debug)]
pub struct Settings {
    spacing: usize,
    treble_frequency: f64,
    bass_frequency: f64,
    treble: f64,
    pan: [f64; 2],
}

impl Settings {
    pub fn treble(&self, input: [f64; 2]) -> [f64; 2] {
        input.map(|x| shape(x, self.treble, [1.0; 3]))
    }

    pub fn mix(&self, treble: [f64; 2], mid: [f64; 2], bass: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|ch| clip::sine((bass[ch] + mid[ch] + treble[ch]) * self.pan[ch]))
    }
}

impl Strip {
    pub fn prepare(&mut self, rate: f64, params: &[f32; 6]) -> Settings {
        let [treble, frequency, amount, bass, pan, fader] = *params;
        self.mid.tune(f64::from(frequency), f64::from(amount));
        self.bass.set(shelf(f64::from(bass)));
        self.fader.set(f64::from(fader) * 2.0);
        let spacing = (math::scale(rate).floor() as usize).clamp(1, 3);
        let (treble_frequency, bass_frequency) = match spacing {
            1 => (0.853, 0.026912),
            2 => (0.4265, 0.013456),
            _ => (0.21325, 0.006728),
        };
        Settings {
            spacing,
            treble_frequency,
            bass_frequency,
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
        let mid = self.mid.process([ml, mr], settings.spacing);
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
        for _ in 0..HISTORY - 1 {
            peak.process([0.0; 2], 3);
        }
        peak.process([1.0, 0.0], 3);
        for _ in 1..189 {
            peak.process([0.0; 2], 3);
        }
        peak.tune(0.5, 1.0);
        let expected = peak.taps[63] * 0.333;
        assert_ne!(expected, 0.0);
        assert_eq!(peak.process([0.0; 2], 3), [expected, 0.0]);
    }
}
