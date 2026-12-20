//! MidBump · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    mid_bump::{self, Equalizer},
    noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Calibrated<State, 9, State, 48000>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Equalizer; 2],
    previous: Option<mid_bump::Settings>,
}

impl airwindows_dsp::resample::Direct<9> for State {
    fn direct(input: [f64; 2], _controls: &[f32; 9]) -> [f64; 2] {
        input
    }
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = (1.0 / 48000.0) * rate;
        let tuning = mid_bump::tune(scale, params.map(f64::from));
        if let Some(previous) = &self.previous {
            tuning.retune(previous, &mut self.channels);
        }
        let tuning = self.previous.insert(tuning);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| self.channels[i].process(input[i], tuning));
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([
        1., 0.5, 0.5, 0., 0.5, 0.5, 0., 0.5, 0.5,
    ]);
}
