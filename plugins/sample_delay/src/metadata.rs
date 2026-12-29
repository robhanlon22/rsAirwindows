use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SampleDelay",
    &[
        Parameter::new("Coarse Delay", 0.0)
            .linear(0.0, 100.0)
            .unit("ms"),
        // Existing CLAP and LV2 sessions store the old 44.1 kHz numbers.
        Parameter::new("Fine Delay", 0.0)
            .linear(0.0, 10.)
            .with_port_range(0., 10. / 44.1, "ms at 44.1 kHz")
            .unit("samples"),
        Parameter::new("Fractional Delay", 0.0)
            .short("Fraction")
            .linear(0., 1.)
            .with_port_range(0., 1. / 44.1, "ms at 44.1 kHz")
            .unit("samples"),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_tail(|rate| (4410. * airwindows_dsp::math::scale(rate) + 10.) as u32 + 1);
