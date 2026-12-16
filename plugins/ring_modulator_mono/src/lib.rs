//! RingModulatorMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, MonoKernel, Precision, math, noise, ramp, ring::Carrier};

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
    carrier: Carrier,
    increment: ramp::Targets<1>,
    seed: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            carrier: Default::default(),
            increment: Default::default(),
            seed: 123_456_789,
        }
    }
}

impl MonoKernel<3> for State {
    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 3],
        samples: &mut [f64],
    ) {
        let [frequency, soar, mix] = params.map(f64::from);
        let increment = self
            .increment
            .update([frequency.powf(5.) / math::scale(rate)]);
        let soar = 0.3 - soar * 0.3;
        let wet = mix.powf(2.);
        for (sample, step) in ramp::mono_frames(samples) {
            let dry = noise::denormal(*sample, self.seed);
            let [delta] = increment.at(step);
            let mut output = self.carrier.process(dry, delta, soar);
            if wet != 1.0 {
                output = output * wet + dry * (1.0 - wet);
            }
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 5.5e-36);
            *sample = output;
        }
    }
}
