//! Console9ChannelMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel, Precision,
    console::{curve, strip::fader_gain},
    noise, ramp,
};

airwindows_dsp::plugin!(mono, ramp::Continuous<State, 1>, metadata::METADATA);

#[derive(Debug)]
struct State {
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self { fpd: 123456789 }
    }
}

impl MonoKernel<1> for State {
    fn render_mono(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        samples: &mut [f64],
    ) {
        let gain = fader_gain(f64::from(params[0]) * 2.);
        for sample in samples {
            let input = noise::denormal(*sample, self.fpd);
            let gain = gain * 0.763932022500211;
            let mut output = curve::scaled_encode(input * gain);
            noise::xorshift(&mut self.fpd);
            noise::dither(&mut output, self.fpd, 5.5e-36);
            *sample = output;
        }
    }
}
