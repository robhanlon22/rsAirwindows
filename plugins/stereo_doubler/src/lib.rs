//! StereoDoubler · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::emphasis,
    math, noise,
    pitch::detune::{Timing, Voice, speeds},
    ramp::Control,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    timing: Timing,
    emphasis: emphasis::Filter,
    voices: [Voice; 2],
    mix: Control,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            timing: Default::default(),
            emphasis: Default::default(),
            voices: std::array::from_fn(|_| Voice::prepared(c)),
            mix: Default::default(),
            noise: Default::default(),
        }
    }

    fn reset(&mut self) {
        for voice in &mut self.voices {
            voice.reset();
        }
        self.emphasis = Default::default();
        self.mix = Control::default();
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
        let timing = self.timing.retune(rate);
        let [speed_l, speed_r] = speeds(params[0]);
        let wet = f64::from(params[1]);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let [a, b] = self.emphasis.process(dry, &timing.emphasis);
            let shifted = [
                self.voices[0].at_rate(a, speed_l, timing),
                self.voices[1].at_rate(b, speed_r, timing),
            ];
            let frame = math::mix(dry, shifted, self.mix.at_rate(wet, rate));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
