//! GlitchShifter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    pitch::{Shifter, Tuning},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<
    State,
    5,
    airwindows_dsp::resample::Linear<4>,
    airwindows_dsp::reverb::Ceiling<4>,
>;

#[derive(Default)]
struct State(Shifter);
impl Kernel<5> for State {
    fn reset(&mut self) {
        self.0.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        _: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[note, trim, tightness, feedback, _] = params;
        let semitones = metadata::semitones(f64::from(note));
        let trim = f64::from(trim) * 2.0 - 1.0;
        // Preserve the continuous Trim response at Note zero. Multiplying
        // ratios keeps that bend independent of the selected interval.
        let bend = 1.0 + if trim < 0.0 { trim * 0.5 } else { trim };
        let speed = (semitones / 12.).exp2() * bend - 1.;
        let tuning = Tuning {
            speeds: [speed; 2],
            tightness,
            feedback: f64::from(feedback) / 1.5,
        };
        self.0.render(precision, tuning, left, right);
    }
}
