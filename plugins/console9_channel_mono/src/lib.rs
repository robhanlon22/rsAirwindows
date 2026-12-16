//! Console9ChannelMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, MonoKernel, Parameter, Precision,
    console::{curve, strip::LinearControl},
    noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "Console9ChannelMono",
    "rscn9m",
    &[Parameter::new("Fader", 0.5)],
);

#[derive(Debug)]
struct State {
    fader: LinearControl,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            fader: LinearControl::default(),
            fpd: 123456789,
        }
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
        self.fader.set(f64::from(params[0]) * 2.0);
        for (sample, ramp) in ramp::mono_frames(samples) {
            let input = noise::denormal(*sample, self.fpd);
            let gain = self.fader.gain(ramp) * 0.763932022500211;
            let mut output = curve::scaled_encode(input * gain);
            noise::xorshift(&mut self.fpd);
            noise::dither(&mut output, self.fpd, 5.5e-36);
            *sample = output;
        }
    }
}
