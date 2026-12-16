//! Console9ChannelMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, MonoKernel, Precision,
    console::{curve, strip::LinearControl},
    noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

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
