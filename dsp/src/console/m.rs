//! ConsoleMC and ConsoleMD split treble and bass with Pear filters,
//! then add a sample-rate-spaced FIR peak to the middle band.
use super::{curve, strip::LinearControl};
use crate::{
    bit_shift, clip,
    pear::{Pole, Tuning},
    ramp::Ramp,
    slew,
};
use std::f64::consts::FRAC_PI_2;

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

/// Four fast Pear sections form a short, fixed impulse. At frame 60
/// the residual is below double precision. Project the whole response
/// once, so the high and low bands recombine at the original phase.
#[derive(Debug, Default)]
struct Crossover {
    body: crate::delay::Fir<128>,
    weights: crate::delay::Weights<128>,
    rate: f64,
}
impl Crossover {
    fn prepare(&mut self, rate: f64) {
        if self.rate == rate {
            return;
        }
        self.rate = rate;
        let mut poles: [Pole; 4] = Default::default();
        self.weights = crate::delay::Weights::new(
            rate / DESIGN_RATE,
            (0..62).map(|i| {
                let mut x = if i == 0 { 1. } else { 0. };
                for pole in &mut poles {
                    x = pole.process(x, 0.4265);
                }
                x
            }),
        );
    }
}

use crate::delay::MidPeak;

/// The MC and MD session rate selects the second Pear bank and a
/// two-sample FIR stride. The sub trim uses the continuous rate ratio.
pub const DESIGN_RATE: f64 = 96000.;
pub const SUB_SCALE: f64 = 44100. / DESIGN_RATE;

#[derive(Debug, Default)]
pub struct Strip {
    pan: crate::ramp::Gains<2>,
    crossover: Crossover,
    splits: [BassSplit; 2],
    mid: MidPeak,
    bass: LinearControl,
    fader: LinearControl,
}

#[derive(Debug)]
pub struct Settings {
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
        self.mid.peak(
            rate,
            (f64::from(frequency) + 0.16).powf(3.),
            f64::from(amount).powf(2.),
        );
        self.bass.set(shelf(f64::from(bass)));
        self.fader.set(f64::from(fader) * 2.0);
        self.crossover.prepare(rate);
        Settings {
            bass_frequency: Tuning::at(0.013456, rate, DESIGN_RATE),
            treble: shelf(f64::from(treble)),
            pan: bit_shift::pan(0, pan),
        }
    }

    /// Return raw treble for the variant-specific smoothing around its shaper.
    #[inline]
    pub fn split(&mut self, input: [f64; 2], ramp: Ramp, settings: &Settings) -> [[f64; 2]; 3] {
        let gain = self.fader.at(ramp);
        let bass = self.bass.at(ramp);
        let [l, r] = input.map(|x| x * gain);
        let [body_l, body_r] = self.crossover.body.process([l, r], &self.crossover.weights);
        let bl = self.splits[0].process(body_l, settings.bass_frequency);
        let br = self.splits[1].process(body_r, settings.bass_frequency);
        let [tl, tr, ml, mr] = [l - body_l, r - body_r, body_l - bl, body_r - br];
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
        let frequency = 0.66_f64.powf(3.);
        peak.peak(192000., frequency, 0.);
        for _ in 0..511 {
            peak.process([0.0; 2]);
        }
        peak.process([1.0, 0.0]);
        for _ in 1..252 {
            peak.process([0.0; 2]);
        }
        peak.peak(192000., frequency, 1.);
        // First frame of the 384-frame transition, on the second half of tap 63.
        let expected =
            (63. * frequency).cos() * frequency * (FRAC_PI_2 / 64.).sin() * 0.5 * (1. / 384.);
        assert_ne!(expected, 0.0);
        assert_eq!(peak.process([0.0; 2]), [expected, 0.0]);
    }
}
