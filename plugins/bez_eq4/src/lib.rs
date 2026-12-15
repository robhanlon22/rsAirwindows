//! BezEQ4 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BezEQ4",
    "rsbze4",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
    ],
);

use airwindows_dsp::bez_eq::{Crossover, Equalizer};

#[derive(Default)]
struct State(Equalizer);

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, upper, lower, bass, a, b, c, d] = params.map(f64::from);
        let scale = math::scale(rate);
        let gains =
            [high, upper, lower, bass].map(|level| ((level + 0.5).powf(3.0) + 2.0) * 0.3333333);
        let [a, b, c, d] = [a - 0.3, b - 0.5, c - 0.7, d - 0.9];
        let high = 0.75 + a * 0.25;
        let low = 0.25 + d * 0.25;
        let mid = (high + low + b + c) * 0.25;
        let crossovers = [(high, b - a), (mid, c - b), (low, d - c)].map(|(frequency, width)| {
            Crossover::short_cycle(frequency / scale, 0.84 + width * 0.1666666)
        });
        self.0.process(precision, &crossovers, gains, left, right);
    }
}
