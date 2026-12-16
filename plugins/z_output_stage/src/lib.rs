//! ZOutputStage · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

use airwindows_dsp::filters::drive::{OutputStage, OutputTuning, input_gain, quintic};

#[derive(Default)]
struct State {
    output: OutputStage,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, output] = params.map(f64::from);
        let gain = input_gain(input);
        let tuning = OutputTuning::new(rate, (15500.0, 0.935), output);
        for (l, r) in left.iter_mut().zip(right) {
            let signal = self.noise.input(*l, *r).map(|sample| sample * gain);
            let frame = self.output.process(signal, &tuning, quintic);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
