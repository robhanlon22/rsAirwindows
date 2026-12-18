use airwindows_dsp::{Menu, Metadata, Parameter, biquad};

#[expect(
    clippy::approx_constant,
    reason = "Preserve Airwindows’ rounded Q default in saved sessions"
)]
pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadNonLin",
    &[
        Parameter::new("Filter Type", 0.0)
            .menu(Menu::with_selector(&["Lowpass", "Bandpass"], |x, _| {
                usize::from(x > 0.5)
            })),
        Parameter::new("Relative Frequency", 0.5)
            .short("Relative Freq")
            .curve(biquad::percent_nyquist)
            .unit("% of Nyquist"),
        Parameter::new("Q", 0.7071).curve(biquad::resonance),
        Parameter::percent("Nonlinearity", 0.0),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);
