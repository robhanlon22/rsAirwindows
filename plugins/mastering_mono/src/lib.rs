//! MasteringMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel,
    mastering::{Mono, Settings},
};
use metadata::MODES;

airwindows_dsp::plugin!(mono, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    channel: Mono,
    seed: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            channel: Mono::default(),
            seed: airwindows_dsp::noise::Stereo::default().left,
        }
    }
}

impl MonoKernel<6> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            channel: Mono::prepared(c),
            seed: airwindows_dsp::noise::Stereo::default().left,
        }
    }
    fn reset(&mut self) {
        self.channel.reset();
        self.seed = airwindows_dsp::noise::Stereo::default().left;
    }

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
        self.channel.mono_block(samples, &settings, &mut self.seed);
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
