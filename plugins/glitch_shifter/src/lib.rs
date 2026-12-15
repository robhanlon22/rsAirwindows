//! GlitchShifter · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::pitch::{Shifter, Tuning};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "GlitchShifter",
    "rsglit",
    &[
        Parameter::new("Note", 0.5)
            .curve(|x| (x * 24.999).trunc() - 12.0)
            .unit("semi"),
        Parameter::new("Trim", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tighten", 0.5),
        Parameter::new("Feedbck", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

#[derive(Default)]
struct State(Shifter);
impl Kernel<5> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[note, trim, tightness, feedback, mix] = params;
        let note = (f64::from(note) * 24.999) as i32 - 12;
        let trim = f64::from(trim) * 2.0 - 1.0;
        let mut speed = (1.0 / 12.0) * f64::from(note) + trim;
        if speed < 0.0 {
            speed *= 0.5;
        }
        let tuning = Tuning {
            speeds: [speed; 2],
            tightness,
            feedback: f64::from(feedback) / 1.5,
            wet: f64::from(mix),
        };
        self.0.render(precision, tuning, left, right);
    }
}
