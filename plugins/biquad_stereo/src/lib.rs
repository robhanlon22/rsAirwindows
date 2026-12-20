//! BiquadStereo · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4, 0b1000>, metadata::METADATA);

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
