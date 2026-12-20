//! PearLiteEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 4, State, 44100>,
        4,
    >,
    metadata::METADATA
);

use airwindows_dsp::pear::{Pole, equalize, frequencies};

#[derive(Default)]
struct State {
    channels: [[[Pole; 3]; 8]; 2],
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<4> for State {
    fn direct(input: [f64; 2], params: &[f32; 4]) -> [f64; 2] {
        let gain = (f64::from(params[0]) + 0.5).sqrt().powi(8);
        input.map(|x| x * gain)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequencies = frequencies(rate, [0.85, 4.1, 7.1]);
        let level = |v: f32| (f64::from(v) + 0.5).sqrt();
        let gains = std::array::from_fn(|i| level(params[i]));
        let bass = level(params[3]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                equalize(input[i], &mut self.channels[i], frequencies, gains, bass)
            });
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
