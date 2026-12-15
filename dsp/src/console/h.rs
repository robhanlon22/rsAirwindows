//! ConsoleH's two parallel equalizers. The detector listens to their input,
//! while makeup gain applies to each return before crossfading.
use super::x2::Dynamics;
use crate::{
    biquad::TransposedState,
    filters::{Bandpass, Coefficients, Lowpass},
};

#[derive(Debug, Default)]
struct Crossover {
    biquad: Coefficients,
    poles: [TransposedState; 2],
    decay: f64,
    tail: [f64; 2],
}

impl Crossover {
    fn tune(&mut self, frequency: f64) {
        self.biquad = Coefficients::tune::<Lowpass>(frequency, 1.0);
        let k = 2.0 - (std::f64::consts::TAU * frequency).cos();
        self.decay = -(k * k - 1.0).sqrt() + k;
    }

    fn split(&mut self, input: f64, channel: usize) -> f64 {
        self.poles[channel].filter(input, self.biquad)
    }

    fn finish(&mut self, input: f64, channel: usize) -> f64 {
        let tail = &mut self.tail[channel];
        *tail = *tail * self.decay + input * (1.0 - self.decay);
        *tail
    }
}

/// Two passes of the three-band mix, with biquads first and one-poles second.
#[derive(Debug, Default)]
pub struct SmoothEq {
    high: Crossover,
    low: Crossover,
    gains: [f64; 3],
}

impl SmoothEq {
    pub fn tune(&mut self, gains: [f64; 3], rate: f64) {
        self.gains = gains.map(|control| {
            let x = (control - 0.5) * 2.0;
            1.0 + x * x.abs() * x.abs()
        });
        if self.gains != [1.0; 3] {
            self.high.tune(4000.0 / rate);
            self.low.tune(200.0 / rate);
        }
    }

    fn mix(&self, input: f64, high: f64, low: f64) -> f64 {
        let [treble, mid, bass] = self.gains;
        low * bass + (high - low) * mid + (input - high) * treble
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.gains == [1.0; 3] {
            return input;
        }
        std::array::from_fn(|ch| {
            let high = self.high.split(input[ch], ch);
            let low = self.low.split(high, ch);
            let first = self.mix(input[ch], high, low);
            let high = self.high.finish(first, ch);
            let low = self.low.finish(high, ch);
            self.mix(first, high, low)
        })
    }
}

#[derive(Debug, Default)]
struct CrushBand {
    first: [TransposedState; 2],
    second: [TransposedState; 2],
    retune: super::strip::Retune,
    input_filter: Coefficients,
    output_filter: Coefficients,
    level: f64,
    factor: f64,
    bias: f64,
}

impl CrushBand {
    fn tune(&mut self, frequency: f64, drive: f64, crush: f64) {
        let gain = self.retune.gain(frequency);
        if gain < 1.0 {
            for state in self.first.iter_mut().chain(&mut self.second) {
                state.z1 *= gain;
                state.z2 *= gain;
            }
        }
        let q = (drive + 0.6180339887498949).powf(2.0);
        self.level = (1.0 - (1.0 - drive).powf(2.0)) * 1.618033988749895;
        self.input_filter = Coefficients::tune::<Bandpass>(frequency, q * 0.6180339887498949);
        self.output_filter = Coefficients::tune::<Bandpass>(frequency, q * 1.618033988749895);
        let bit = crush * 2.0 - 1.0;
        // Center bypasses quantization. Only the negative half biases the floor.
        self.factor = if bit == 0.0 {
            0.0
        } else {
            2.0_f64.powf(((1.0 - bit.abs()) * 16.0).clamp(0.5, 16.0))
        };
        self.bias = if bit < 0.0 { 0.5 / self.factor } else { 0.0 };
    }

    #[inline]
    fn process(&mut self, sample: f64, channel: usize) -> f64 {
        if channel == 0 {
            self.retune.advance();
        }
        let mut x = self.first[channel].bandpass(sample * self.level.abs(), self.input_filter);
        if self.factor != 0.0 {
            x = (x * self.factor + self.bias).floor() / self.factor;
        }
        let output = self.second[channel].bandpass(x, self.output_filter);
        self.first[channel].bound::<64>();
        self.second[channel].bound::<64>();

        output * self.level
    }
}

#[derive(Debug, Default)]
pub struct Equalizer {
    smooth: SmoothEq,
    bands: [CrushBand; 4],
    blend: f64,
}

impl Equalizer {
    pub fn tune(&mut self, gains: [f64; 3], blend: f64, bands: [[f64; 3]; 4], rate: f64) {
        self.smooth.tune(gains, rate);
        self.blend = blend;
        if blend == 0.0 {
            return;
        }
        // Frequency law, span, offset in Hz and minimum normalized cutoff.
        let ranges = [
            (2.0, 16000.0, 1000.0, 0.0001),
            (3.0, 7000.0, 300.0, 0.0001),
            (3.0, 3000.0, 40.0, 0.00001),
            (4.0, 1000.0, 20.0, 0.00001),
        ];
        for ((band, [frequency, drive, crush]), (exponent, span, offset, minimum)) in
            self.bands.iter_mut().zip(bands).zip(ranges)
        {
            let cutoff = (frequency.powf(exponent) * span + offset) / rate;
            band.tune(cutoff.max(minimum), drive, crush);
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2], dynamics: &Dynamics) -> [f64; 2] {
        let smooth = self.smooth.process(input);
        std::array::from_fn(|ch| {
            let crushed = if self.blend == 0.0 {
                0.0
            } else {
                let [treble, high_mid, low_mid, bass] = &mut self.bands;
                treble.process(input[ch], ch)
                    + high_mid.process(input[ch], ch)
                    + low_mid.process(input[ch], ch)
                    + bass.process(input[ch], ch)
            };
            dynamics.boost(smooth[ch]) * (1.0 - self.blend) + dynamics.boost(crushed) * self.blend
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rapid_crush_retunes_do_not_poison_the_resonators() {
        let mut eq = Equalizer::default();
        let dynamics = Dynamics::new(1.0, 0.5, 0.5, 0.5, 1.0);
        for i in 0..1536 {
            let cutoff = f64::from(i % 2);
            eq.tune([1.0; 3], 1.0, [[cutoff, 1.0, 0.5]; 4], 44100.0);
            let input = if i == 0 { [1e-8, -1e-8] } else { [0.0; 2] };
            let output = eq.process(input, &dynamics);
            assert!(output.iter().all(|x| x.abs() < 0.0001), "sample {i}");
        }
    }

    #[test]
    fn a_dry_crossfade_freezes_only_the_crushed_return() {
        let mut eq = Equalizer::default();
        let dynamics = Dynamics::new(1.0, 0.5, 0.5, 0.5, 1.0);
        let mut process = |blend, input| {
            eq.tune([0.5; 3], blend, [[0.5; 3]; 4], 44100.0);
            eq.process(input, &dynamics)
        };
        let first = process(1.0, [1.0, 0.0]);
        assert_ne!(first[0], 0.0);
        assert_eq!(process(0.0, [0.0, 1.0]), [0.0, 1.0]);
        let resumed = process(1.0, [0.0; 2]);
        assert_ne!(resumed[0], 0.0);
        assert_eq!(resumed[1], 0.0);
    }
}
