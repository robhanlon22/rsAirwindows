//! HighImpact · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "HighImpact",
    "rshimp",
    &[
        Parameter::new("Impact", 0.0),
        Parameter::new("Output Level", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    previous: [f64; 2],
}

fn boost_attack(mut sample: f64, mut density: f64, amount: f64) -> f64 {
    while density > 1.0 {
        sample = crate::clip::sine(sample * 1.57079633);
        density -= 1.0;
    }
    sample * (1.0 - amount) + crate::clip::sine(sample * 1.57079633) * amount
}

fn add_sustain(x: f64, amount: f64) -> f64 {
    let phase = (x.abs() * 1.57079633).min(1.57079633);
    x * (1.0 - amount) + (1.0 - phase.cos()).copysign(x) * amount
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [impact, trim, wet] = params.map(f64::from);
        let density = impact * 5.0;
        let amount = density / 5.0;
        let sustain = 1.0 - 1.0 / (1.0 + density * impact);
        let threshold = 1.25 - amount;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let shaped = std::array::from_fn(|i| {
                let attack = boost_attack(input[i], density, amount);
                let body = add_sustain(attack, sustain);
                let limited = crate::console::channel::limit(body, self.previous[i], threshold);
                self.previous[i] = limited;
                limited * trim
            });
            let output = crate::math::mix(input, shaped, wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
