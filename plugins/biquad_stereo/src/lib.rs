//! BiquadStereo · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, filters};

const MODES: Menu = Menu::indexed(&["Lowpass", "Highpass", "Bandpass", "Notch"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadStereo",
    "rsbiqs",
    &[
        Parameter::new("Type", 0.0).menu(MODES),
        Parameter::new("Freq", 0.499_950_02).linear(0.0001, 1.0),
        Parameter::new("Q", 0.023_244_414).linear(0.01, 30.0),
        Parameter::new("Inv/Dry/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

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
