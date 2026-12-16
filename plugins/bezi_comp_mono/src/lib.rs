//! BeziCompMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, MonoKernel,
    bezi::{Compression, Envelope},
    clip::ClipOnly2,
    noise,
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
    envelope: Envelope,
    clip: ClipOnly2,
    seed: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            envelope: Envelope::default(),
            clip: ClipOnly2::default(),
            seed: 123_456_789,
        }
    }
}

impl MonoKernel<3> for State {
    fn render_mono(
        &mut self,
        _precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        samples: &mut [f64],
    ) {
        let settings = Compression::new(*params, sample_rate);
        for sample in samples {
            let dry = noise::denormal(*sample, self.seed);
            let gain = self.envelope.gain(dry.abs(), &settings);
            let mut output = self.clip.process(settings.apply(dry, gain));

            // BeziCompMono applies float dither in both precision modes.
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 5.5e-36);
            *sample = output;
        }
    }
}
