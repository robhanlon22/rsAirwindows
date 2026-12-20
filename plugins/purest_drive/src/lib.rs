//! PurestDrive · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::Drive, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,1>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    drive: [Drive; 2],
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tap = airwindows_dsp::delay::FractionalTap::new(airwindows_dsp::math::scale(rate));
        let intensity = f64::from(params[0]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| self.drive[i].blend_at(input[i], intensity, tap));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
