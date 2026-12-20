use airwindows_dsp::{Metadata, Parameter, tape::fatness};

pub(super) const MAX_DELAY: usize = 44_000;

pub(super) fn delay_samples(delay: f32) -> usize {
    (MAX_DELAY as f32 * delay) as usize
}

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeDelay",
    &[
        Parameter::percent("Dry", 1.0),
        Parameter::percent("Wet", 0.0),
        Parameter::new("Delay", 0.5)
            .curve(|x| delay_samples(x as f32) as f64 * 1000. / 44100.)
            .unit("ms"),
        Parameter::new("Feedback", 0.0).linear(0.0, 130.0).unit("%"),
        Parameter::new("Lean/Fat", 1.0).bipolar_percent(),
        Parameter::new("Depth", 0.0)
            .curve(fatness::tap_count)
            .unit("taps"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
