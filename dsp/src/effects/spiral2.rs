//! Spiral2 · Airwindows (MIT)
use crate::console::curve;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Spiral2",
    "rsspis",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Presence", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    bass: [[f64; 2]; 2],
    previous: [f64; 2],
    bank: usize,
}

fn presence_curve(sample: f64, previous: f64) -> f64 {
    let magnitude = previous.abs();
    (sample * magnitude).sin() / if magnitude == 0.0 { 1.0 } else { magnitude }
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
        let &[drive, cutoff, presence, trim, wet] = params;
        let gain = (f64::from(drive) * 2.0).powf(2.0);
        let amount = f64::from(cutoff).powf(3.0) / crate::math::scale(rate);
        let presence = f64::from(presence);
        let trim = f64::from(trim);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bass = &mut self.bass[self.bank];
            let shaped = std::array::from_fn(|i| {
                let driven = input[i] * gain;
                bass[i] = bass[i] * (1.0 - amount) + driven * amount;
                let high = driven - bass[i];
                let body = curve::spiral(high) * trim;
                if presence > 0.0 {
                    let bright = presence_curve(high, self.previous[i] * gain) * trim;
                    body * (1.0 - presence) + bright * presence
                } else {
                    body
                }
            });
            self.previous = input;
            self.bank ^= 1;
            let output = crate::math::mix(input, shaped, f64::from(wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
