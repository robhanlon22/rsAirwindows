//! MasteringMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, MonoKernel,
    mastering::{Channel, Settings},
};
use metadata::MODES;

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
    channel: Channel,
    seed: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            channel: Channel::default(),
            seed: airwindows_dsp::noise::Stereo::default().left,
        }
    }
}

impl MonoKernel<6> for State {
    fn render_mono(
        &mut self,
        _precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        samples: &mut [f64],
    ) {
        let settings = Settings::new(
            sample_rate,
            *params,
            MODES,
            airwindows_dsp::Precision::Single,
        );
        for sample in samples {
            *sample = self.channel.mono(*sample, &settings, &mut self.seed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DESCRIPTOR;

    #[test]
    fn paul_dither_keeps_moving_on_a_steady_signal() {
        let mut processor = (DESCRIPTOR.create)();
        let mut samples = [0.125; 1024];
        let mut right = samples;
        // Settle the filters on an exactly representable 24-bit level.
        processor.process(
            44100.0,
            &[0.0, 0.5, 0.5, 0.5, 0.5, 0.6],
            &mut samples,
            &mut right,
        );
        assert_eq!(samples, right);
        assert!(samples[768..].windows(2).any(|pair| pair[0] != pair[1]));
    }
}
