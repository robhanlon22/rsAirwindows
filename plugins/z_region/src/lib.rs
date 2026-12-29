//! ZRegion · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    filters::{
        drive,
        regions::{Bands, Region},
    },
    math, noise, resample,
};

// The original steps directly between tunings. ZRegion2 interpolates.
airwindows_dsp::plugin!(stereo, resample::SteppedWet<State, 5, 4>, metadata::METADATA);

#[derive(Default)]
struct State {
    region: Region,
    output: drive::OutputStage,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, first, last, poles, wet] = params.map(f64::from);
        let bands = Bands::new(sample_rate, first, last, poles);
        let mut region = self.region.prepare(&bands, left.len());
        let gain = drive::input_gain(input);
        let tuning = self.output.prepare(sample_rate, (15500.0, 0.935), 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let filtered = region.process(dry.map(|x| x * gain));
            let output = self.output.process(filtered, &tuning, drive::quintic);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}
