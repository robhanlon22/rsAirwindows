//! DeBez · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, de_rez, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

struct Clock {
    step: f64,
    trim: f64,
    stepped: bool,
}

impl Clock {
    fn new(control: f64) -> Self {
        let stepped = control <= 1.0;
        let folded = if stepped {
            control
        } else {
            1.0 - (control - 1.0)
        };
        let mut step = folded.powf(3.0).clamp(0.0005, 1.0);
        let trim = if stepped {
            let period = (1.0 / step).trunc();
            step = 1.0 / period;
            1.0 - step * (period / (period + 1.0))
        } else {
            let half = step * 0.5;
            1.0 - half.powf(1.0 / half)
        };
        Self {
            step,
            trim,
            stepped,
        }
    }

    fn advance(&self, phase: &mut f64, step: f64) -> bool {
        *phase += step;
        if *phase <= 1.0 {
            return false;
        }
        // Only the continuous half of DeBez carries fractional overshoot.
        *phase = if self.stepped { 0.0 } else { *phase - 1.0 };
        true
    }
}

struct Quantizer {
    factor: f64,
    bias: f64,
}

impl Quantizer {
    fn new(control: f64) -> Self {
        let bits = ((1.0 - control.abs()) * 16.0).clamp(0.5, 16.0);
        let factor = 2.0_f64.powf(bits);
        let bias = if control < 0.0 { 0.5 / factor } else { 0.0 };
        Self { factor, bias }
    }

    fn quantize(&self, x: f64) -> f64 {
        (x * self.factor + self.bias).floor() / self.factor
    }
}

#[derive(Debug, Default)]
struct Channel {
    sum: f64,
    previous_sum: f64,
    points: [f64; 3],
    previous_output: f64,
}

impl Channel {
    fn capture(&mut self, quantizer: &Quantizer) {
        let total = std::mem::take(&mut self.sum);
        let average = (total + self.previous_sum) * 0.5;
        self.previous_sum = total;
        self.points = [quantizer.quantize(average), self.points[0], self.points[1]];
    }

    fn reconstruct(&mut self, t: f64) -> f64 {
        let output = de_rez::quadratic_sum(self.points, t) * 0.125;
        output + std::mem::replace(&mut self.previous_output, output)
    }
}

#[derive(Debug)]
struct State {
    channels: [Channel; 2],
    phase: f64,
    controls: ramp::Targets<3>,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            channels: Default::default(),
            phase: 1.0,
            controls: Default::default(),
            noise: Default::default(),
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, resolution, mix] = params.map(|v| f64::from(v) * 2.0);
        let clock = Clock::new(frequency);
        // The step ramps over the block. The clock mode and trim switch immediately.
        let controls = self.controls.update([clock.step, resolution, mix]);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let [step, resolution, mix] = controls.at(ramp);
            for (channel, x) in self.channels.iter_mut().zip(input) {
                channel.sum += x * step;
            }
            if clock.advance(&mut self.phase, step) {
                let quantizer = Quantizer::new(resolution - 1.0);
                for channel in &mut self.channels {
                    channel.capture(&quantizer);
                }
            }
            let blend = mix - 1.0;
            let dry = (1.0 - blend).clamp(0.0, 1.0);
            let wet = blend.clamp(-1.0, 1.0);
            let output = std::array::from_fn(|ch| {
                let sample = self.channels[ch].reconstruct(self.phase * clock.trim);
                wet * sample + dry * input[ch]
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepped_and_continuous_clocks_differ_only_after_crossing_one() {
        for (control, expected) in [(0.5, 0.0), (1.5, 0.25)] {
            let clock = Clock::new(control);
            let mut phase = 0.75;
            assert!(!clock.advance(&mut phase, 0.25));
            assert!(clock.advance(&mut phase, 0.25));
            assert_eq!(phase, expected);
        }
    }
}
