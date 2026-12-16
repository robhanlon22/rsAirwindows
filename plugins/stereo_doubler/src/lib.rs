//! StereoDoubler · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    delay::modulation::Emphasis,
    math, noise,
    pitch::detune::{Voice, speeds},
    resample,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StereoDoubler",
    "rssdub",
    &[
        Parameter::new("Detune", 0.6).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 0.6),
    ],
);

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
                self.interpolation.push([
                    shifted[0] * wet + dry[0] * (1.0 - wet),
                    shifted[1] * wet + dry[1] * (1.0 - wet),
                ]);
            }
            [*l, *r] = self.noise.output(self.interpolation.frame(), precision);
        }
    }
}
