//! Dirt · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dirt",
    "rsdirt",
    &[
        Parameter::new("Gain", 0.1),
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    bass: [f64; 2],
    filters: [crate::biquad::Stereo; 7],
}

// A cutoff jump can put the resonator outside the useful part of the polynomial.
// Bound its input before amplification in the following stage.
fn shape(sample: f64, gain: f64) -> f64 {
    let x = sample.clamp(-2.0, 2.0);
    (x - x * x.abs() * 0.5) * gain
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, lowpass, highpass, pad, wet] = params.map(f64::from);
        let gain = 1.0 - (1.0 - gain).powf(2.0) + 1.0;
        let cutoff = (lowpass * 25000.0 / rate).clamp(0.001, 0.49);
        let amount = (highpass.powf(3.0) * 0.5).max(1e-8) / crate::math::scale(rate);
        let resonance = [
            4.46570214, 1.51387132, 0.93979296, 0.70710678, 0.59051105, 0.52972649, 0.50316379,
        ];
        for (filter, q) in self.filters.iter_mut().zip(resonance) {
            filter.freq = cutoff;
            filter.reso = q;
            filter.tune_lowpass();
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let dry = [*l, *r];
            let mut frame: [f64; 2] = std::array::from_fn(|i| {
                if self.bass[i].abs() < 1.18e-33 {
                    self.bass[i] = 0.0;
                }
                crate::console::channel::highpass(input[i], &mut self.bass[i], amount)
                    .clamp(-1.0, 1.0)
            });
            for (index, filter) in self.filters.iter_mut().enumerate() {
                if index != 0 {
                    frame = frame.map(|x| shape(x, gain));
                }
                frame = [filter.left(frame[0]), filter.right(frame[1])];
            }
            let output = std::array::from_fn(|i| frame[i] * wet * pad + dry[i] * (1.0 - wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
