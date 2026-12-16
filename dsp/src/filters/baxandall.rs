//! Interleaved treble and bass shelves.
use super::integrator::{Stereo, Tuning};

#[derive(Debug, Default)]
pub struct Shelves {
    treble: Tuning,
    bass: Tuning,
    high: f64,
    low: f64,
}

impl Shelves {
    pub fn new(treble: [f64; 3], bass: [f64; 3]) -> Self {
        let [high, treble_freq, treble_q] = treble;
        let [low, bass_freq, bass_q] = bass;
        Self {
            treble: Tuning::lowpass(treble_freq.min(0.45), treble_q),
            bass: Tuning::lowpass(bass_freq.min(0.45), bass_q),
            high,
            low,
        }
    }

    pub fn quadratic(rate: f64, treble: f64, bass: f64) -> Self {
        let level = |x: f64| (x * 2.0).powf(2.0);
        let frequency = |x: f64| (2000.0 * level(x) + 200.0) / rate;
        Self::new(
            [level(treble), frequency(treble), 0.57735026919],
            [level(bass), frequency(1.0 - bass), 0.57735026919],
        )
    }

    pub fn decibels(rate: f64, treble: f64, bass: f64, range: f64) -> Self {
        let gain = |control: f64| (control * range - range * 0.5) / 20.0;
        let high = 10.0f64.powf(gain(treble));
        let low = 10.0f64.powf(gain(bass));
        Self::new(
            [high, 4410.0 * high / rate, 0.4],
            [low, 8820.0 * 10.0f64.powf(-gain(bass)) / rate, 0.2],
        )
    }
}

#[derive(Debug, Default)]
pub struct Tone {
    high: [Stereo; 2],
    low: [Stereo; 2],
    bank: usize,
    settings: Shelves,
}

impl Tone {
    /// A gain increase should boost new audio without amplifying a tail
    /// from the old setting. A cut already attenuates both on output.
    pub fn tune(&mut self, settings: Shelves) {
        for (banks, previous, next) in [
            (&mut self.high, self.settings.high, settings.high),
            (&mut self.low, self.settings.low, settings.low),
        ] {
            if next > previous {
                for bank in banks {
                    bank.attenuate(previous / next);
                }
            }
        }
        self.settings = settings;
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let high = &mut self.high[self.bank];
        let low = &mut self.low[self.bank];
        self.bank ^= 1;
        let crossover = high.filter(input, self.settings.treble);
        let bass = low.filter(input, self.settings.bass);
        high.bound::<16>();
        low.bound::<16>();
        std::array::from_fn(|ch| {
            bass[ch] * self.settings.low + (input[ch] - crossover[ch]) * self.settings.high
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_a_muted_shelf_leaves_both_banks_quiet() {
        let mut tone = Tone::default();
        tone.tune(Shelves::quadratic(48000., 0., 0.));
        for _ in 0..513 {
            assert_eq!(tone.process([0.5, -0.25]), [0., 0.]);
        }
        tone.tune(Shelves::quadratic(48000., 1., 1.));
        for _ in 0..64 {
            assert_eq!(tone.process([0.; 2]), [0.; 2]);
        }
        assert_ne!(tone.process([0.25, -0.125]), [0.; 2]);
    }
}
