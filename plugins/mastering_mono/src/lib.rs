//! MasteringMono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Menu, Parameter,
    mastering::{Channel, Settings},
};

const MODES: Menu = Menu::indexed(&["Dark", "Ten Nines", "TPDF", "PaulDither", "NJAD", "Bypass"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "MasteringMono",
    "rsmasm",
    &[
        Parameter::new("Glue", 0.0),
        Parameter::new("Scope", 0.5),
        Parameter::new("Skronk", 0.5),
        Parameter::new("Girth", 0.5),
        Parameter::new("Drive", 0.5),
        Parameter::new("Dither", 1.0).menu(MODES),
    ],
)
.with_latency(1);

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

impl Kernel<6> for State {
    fn render(
        &mut self,
        _precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        _right: &mut [f64],
    ) {
        let settings = Settings::new(
            sample_rate,
            *params,
            MODES,
            airwindows_dsp::Precision::Single,
        );
        for sample in left {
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
