//! SoftClock2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clock};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SoftClock2",
    "rssfc2",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo).unit("bpm"),
        Parameter::new("Count", 0.2).menu(clock::COUNTS),
        Parameter::new("Tuple", 0.2)
            .curve(clock::subdivision)
            .unit("th note"),
        Parameter::new("Swing", 0.0),
        Parameter::new("Peak", 0.0),
        Parameter::new("Valley", 0.0),
        Parameter::new("Accents", 0.5),
        Parameter::new("Boost", 0.5),
        Parameter::new("Speed", 0.5),
    ],
);

#[derive(Default)]
struct State(clock::Clock);
impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            tempo,
            count,
            tuple,
            swing,
            peak,
            valley,
            accents,
            boost,
            speed,
        ] = params;
        let t = clock::Timing::new(sample_rate, tempo, count, tuple);
        self.0.pattern(
            &t,
            clock::Pattern {
                first: 0.9,
                first_offset: f64::from(peak) * t.samples * 0.33333,
                accent_offset: f64::from(valley) * t.samples * 0.33333,
                swing: f64::from(swing) * t.samples * 0.66666,
                swagger: 0.0,
            },
        );
        let pulse = clock::Pulse::new(sample_rate, accents, boost, speed);
        self.0.render(&t, pulse, precision, left, right);
    }
}
