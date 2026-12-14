//! Interleaved treble and bass shelves.
use super::{Coefficients, Lowpass, Section};

pub(crate) struct Shelves {
    treble: Coefficients,
    bass: Coefficients,
    high: f64,
    low: f64,
}

impl Shelves {
    pub(crate) fn new(treble: [f64; 3], bass: [f64; 3]) -> Self {
        let [high, treble_freq, treble_q] = treble;
        let [low, bass_freq, bass_q] = bass;
        Self {
            treble: Coefficients::tune::<Lowpass>(treble_freq.min(0.45), treble_q),
            bass: Coefficients::tune::<Lowpass>(bass_freq.min(0.45), bass_q),
            high,
            low,
        }
    }

    pub(crate) fn quadratic(rate: f64, treble: f64, bass: f64) -> Self {
        let level = |x: f64| (x * 2.0).powf(2.0);
        let frequency = |x: f64| (2000.0 * level(x) + 200.0) / rate;
        Self::new(
            [level(treble), frequency(treble), 0.57735026919],
            [level(bass), frequency(1.0 - bass), 0.57735026919],
        )
    }

    pub(crate) fn decibels(rate: f64, treble: f64, bass: f64, range: f64) -> Self {
        let gain = |control: f64| (control * range - range * 0.5) / 20.0;
        let high = 10.0f64.powf(gain(treble));
        let low = 10.0f64.powf(gain(bass));
        Self::new(
            [high, 4410.0 * high / rate, 0.4],
            [low, 8820.0 * 10.0f64.powf(-gain(bass)) / rate, 0.2],
        )
    }
}

#[derive(Default)]
pub(crate) struct Tone {
    high: [Section; 2],
    low: [Section; 2],
    bank: usize,
}

impl Tone {
    pub(crate) fn process<const BOUND: bool>(
        &mut self,
        input: [f64; 2],
        settings: &Shelves,
    ) -> [f64; 2] {
        let high = &mut self.high[self.bank];
        let low = &mut self.low[self.bank];
        self.bank ^= 1;
        let crossover = high.filter::<false>(input, settings.treble);
        let bass = low.filter::<false>(input, settings.bass);
        if BOUND {
            for history in high.history.iter_mut().chain(&mut low.history) {
                crate::biquad::bound_history::<16>(history, 0);
            }
        }
        std::array::from_fn(|ch| {
            bass[ch] * settings.low + (input[ch] - crossover[ch]) * settings.high
        })
    }
}
