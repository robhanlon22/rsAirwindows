//! StereoDoubler · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::modulation::Emphasis,
    math, noise,
    pitch::detune::{Voice, speeds},
    resample,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    emphasis: Emphasis,
    voices: [Voice; 2],
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        for voice in &mut self.voices {
            voice.reset();
        }
        self.emphasis = Emphasis::default();
        self.interpolation = resample::Interpolator::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.interpolation.configure(math::scale(rate));
        let [speed_l, speed_r] = speeds(params[0]);
        let wet = f64::from(params[1]);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let [a, b] = self.emphasis.process(dry);
                let shifted = [
                    self.voices[0].process(a, speed_l),
                    self.voices[1].process(b, speed_r),
                ];
                self.interpolation.push(shifted);
            }
            let frame = math::mix(dry, self.interpolation.frame(), wet);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
