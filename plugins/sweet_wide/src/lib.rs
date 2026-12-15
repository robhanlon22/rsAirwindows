//! SweetWide · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SweetWide",
    "rsswid",
    &[Parameter::new("Soar", 0.0), Parameter::new("Un/Wide", 0.5)],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

fn match_magnitude(input: f64, own: f64, other: f64, soar: f64) -> f64 {
    if input > 0.0 {
        ((other / own).sqrt() * own - soar).max(0.0)
    } else if input < 0.0 {
        (-(other / own).sqrt() * own + soar).min(0.0)
    } else {
        0.0
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [soar, width] = params.map(f64::from);
        let soar = 0.3 - soar * 0.3;
        let blend = -(width - 0.5);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let levels = input.map(|x| x.abs() + soar * soar);
            let frame = std::array::from_fn(|i| {
                let matched = match_magnitude(input[i], levels[i], levels[1 - i], soar);
                matched * blend + input[i] * (1.0 - blend)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
