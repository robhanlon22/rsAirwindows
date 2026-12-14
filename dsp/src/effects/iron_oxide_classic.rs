//! IronOxideClassic · Airwindows (MIT)
use crate::tape;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "IronOxideClassic",
    "rsfeoc",
    &[
        Parameter::new("Input Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Tape Speed", 0.562_341_33)
            .curve(|x| x * x * x * x * 148.5 + 1.5)
            .unit("ips"),
        Parameter::new("Output Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    oxide: tape::Oxide,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, speed, trim] = params;
        let input_gain = 10_f64.powf((f64::from(drive) * 36.0 - 18.0) / 20.0);
        let output_gain = 10_f64.powf((f64::from(trim) * 36.0 - 18.0) / 20.0);
        let scale = crate::math::scale(rate);
        let ips = tape::inches_per_second(speed);
        let response = tape::OxideResponse::new(ips, ips, scale);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = self
                .oxide
                .process(input, input_gain, &response)
                .map(|x| x * output_gain);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
