//! SoftClock · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clock};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SoftClock",
    "rssftc",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo),
        Parameter::new("Count", 0.2).curve(clock::count),
        Parameter::new("Tuple", 0.2).curve(clock::subdivision),
        Parameter::new("Swing", 0.0),
        Parameter::new("BigBeat", 0.0),
        Parameter::new("Accents", 0.5),
        Parameter::new("Boost", 0.5),
        Parameter::new("Speed", 0.5),
    ],
);

#[derive(Default)]
struct State(clock::Clock);
impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[tempo, count, tuple, swing, big_beat, accents, boost, speed] = params;
        let t = clock::Timing::new(sample_rate, tempo, count, tuple);
        self.0.pattern(
            &t,
            clock::Pattern {
                first: 1.0,
                first_offset: 0.0,
                accent_offset: f64::from(big_beat) * t.samples * 0.33333,
                swing: f64::from(swing) * t.samples * 0.66666,
                swagger: 0.0,
            },
        );
        let pulse = clock::Pulse::new(sample_rate, accents, boost, speed);
        self.0.render(&t, pulse, precision, left, right);
    }
}
