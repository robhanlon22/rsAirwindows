//! BiquadStack · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    filters::parametric::{self, Band, Tuning},
    noise, ramp,
};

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

#[derive(Debug, Default)]
struct State {
    band: Band,
    previous: Tuning,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, drive, resonance] = params.map(f64::from);
        let cutoff = (frequency.powf(4.0) * 19980.0 + 20.0) / sample_rate;
        let target = Tuning::new(cutoff, drive, resonance);
        if !self.previous.is_initialized() {
            self.previous = target;
        }
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let settings = self.previous.interpolate(&target, ramp);
            let band = self.band.process(input, &settings);
            self.band.bound::<16>();
            let output = parametric::mix(input, band, 1.0);
            [*l, *r] = self.noise.output(output, precision);
        }
        self.previous = target;
    }
}
