//! PDBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console, noise};

airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<State,2,0b10>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    gain: console::Chase,
    drive: [console::Drive; 2],
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, intensity] = params.map(f64::from);
        self.gain.set_at(gain, rate, 44100.);
        let step = airwindows_dsp::delay::FractionalTap::new(airwindows_dsp::math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let dry = input.map(|x| console::curve::arcsine(x * gain));
            let output = std::array::from_fn(|i| self.drive[i].blend_at(dry[i], intensity, step));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
