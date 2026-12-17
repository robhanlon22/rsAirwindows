//! ZRegion2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, ramp, stages::StereoSilence};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::filters::{
    drive,
    regions::{Bands, RampedRegion},
    z::Output,
};

#[derive(Debug, Default)]
struct State {
    silence: StereoSilence,
    region: RampedRegion,
    output: Output,
    controls: ramp::Targets<3>,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, first, last, poles, mix] = params.map(f64::from);
        let gain = drive::input_gain(input);
        let controls = self.controls.update([gain, poles, mix]);
        let gains = self.region.tune(&Bands::new(rate, first, last, poles));
        self.output.tune(rate);
        for (l, r, step) in ramp::frames(left, right) {
            let quiet = self.silence.count_frame([*l, *r]);
            let dry = self.noise.high_gain_input(*l, *r);
            let [trim, depth, wet] = controls.at(step);
            let bands = self
                .region
                .process(dry.map(|x| x * trim), &gains, depth, step, quiet);
            let shaped = self.output.process(bands);
            [*l, *r] = self.noise.output(math::mix(dry, shaped, wet), precision);
        }
    }
}
