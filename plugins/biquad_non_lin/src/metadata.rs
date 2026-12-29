use airwindows_dsp::{Menu, Metadata, Parameter, biquad};

#[expect(
    clippy::approx_constant,
    reason = "Preserve Airwindows’ rounded Q default in saved sessions"
)]
pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadNonLin",
    &[
        Parameter::new("Filter Type", 0.0).menu(MODES),
        Parameter::new("Frequency", 0.5)
            .curve(biquad::cubic_percent)
            .unit("% Nyquist"),
        Parameter::new("Q", 0.7071).curve(biquad::resonance),
        Parameter::percent("Nonlinearity", 0.0),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);

pub(super) const MODES: Menu =
    Menu::with_selector(&["Lowpass", "Bandpass"], |x, _| usize::from(x > 0.5));
