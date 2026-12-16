//! ZOutputStage · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::drive::{OutputStage, OutputTuning, input_gain, quintic},
    noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    output: OutputStage,
    noise: noise::Stereo,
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
        let [input, output] = params.map(f64::from);
        let gain = input_gain(input);
        let tuning = OutputTuning::new(rate, (15500.0, 0.935), output);
        for (l, r) in left.iter_mut().zip(right) {
            let signal = self
                .noise
                .high_gain_input(*l, *r)
                .map(|sample| sample * gain);
            let frame = self.output.process(signal, &tuning, quintic);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
