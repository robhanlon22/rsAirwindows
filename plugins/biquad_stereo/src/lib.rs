//! BiquadStereo · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, filters};
use metadata::MODES;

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

#[derive(Default)]
struct State(filters::classic::Cascade<1>);

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [mode, freq, q, wet] = *params;
        // Reproduce the original AU's Float32 parameter conversions and output dither.
        let settings = filters::classic::Settings::new(
            filters::classic::Mode::from_number(MODES.index(mode) + 1),
            f64::from((9.999999747378752e-05 + f64::from(freq) * 0.9999000000025262) as f32),
            f64::from((0.009999999776482582 + f64::from(q) * 29.990000000223517) as f32),
            f64::from((-1.0 + f64::from(wet) * 2.0) as f32),
        );
        self.0.process(Precision::Single, &settings, left, right);
    }
}
