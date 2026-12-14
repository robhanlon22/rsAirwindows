//! Density2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Density2",
    "rsden2",
    &[
        Parameter::new("Density", 0.2).linear(-1.0, 4.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    channels: [Channel; 2],
}

#[derive(Default)]
struct Channel {
    residual: crate::antialias::Residual,
    bass: [f64; 2],

    last: f64,
}

impl Channel {
    fn process(&mut self, x: f64, amount: f64, curve: &crate::console::curve::Density) -> f64 {
        let midpoint = self.residual.midpoint(x);
        let half = self.correct(midpoint, 1, amount, curve);
        let full = self.correct(x, 0, amount, curve);
        let sample = x + (full + half + self.last) / 1.187;
        self.last = full / 2.0;
        sample
    }

    fn correct(
        &mut self,
        x: f64,
        bank: usize,
        amount: f64,
        curve: &crate::console::curve::Density,
    ) -> f64 {
        let filtered = crate::console::channel::highpass(x, &mut self.bass[bank], amount);
        let delta = curve.process(filtered) - x;
        self.residual.push(delta, bank)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, cutoff, trim, wet] = params.map(f64::from);
        let amount = cutoff.powf(3.0) / crate::math::scale(rate);
        let curve = crate::console::curve::Density::new(drive);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let processed: [f64; 2] =
                std::array::from_fn(|i| self.channels[i].process(input[i], amount, &curve) * trim);
            let output = std::array::from_fn(|i| input[i] * (1.0 - wet) + processed[i] * wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
