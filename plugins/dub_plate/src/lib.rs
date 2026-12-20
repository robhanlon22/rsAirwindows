//! DubPlate · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Calibrated<State,0,State,44100>, metadata::METADATA);

use airwindows_dsp::groove::{Cutter, Settings};

#[derive(Default)]
struct State {
    cutter: Cutter,
    noise: noise::Stereo,
}
impl airwindows_dsp::resample::Direct<0> for State {
    fn direct(input: [f64; 2], _params: &[f32; 0]) -> [f64; 2] {
        let gain = 0.5 * 0.414;
        input.map(|x| x * gain)
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(
            rate,
            0.287496 * 0.1,
            0.20123 * 0.1,
            [0.15, 0.127],
            [0.414, 0.586],
        );
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.cutter.process(input, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
