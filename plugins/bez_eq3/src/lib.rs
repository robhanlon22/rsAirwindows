//! BezEQ3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BezEQ3",
    "rsbzes",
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
        let gains = [high, upper, lower, bass].map(|level| ((level + 0.5).powf(3.0) + 3.0) * 0.25);
        let a = 1.0 - (1.0 - a).powf(2.0) - 0.5;
        let b = b - 0.5;
        let c = c - 0.5;
        let d = d.powf(2.0) - 0.5;
        let speed = |x: f64| x.powf(1.618) / scale;
        let high = speed(0.75 + (a + a + a + b) * 0.125);
        let low = speed(0.25 + (c + d + d + d) * 0.125);
        let mid = speed(high * 0.5 + low * 0.5 + (b + c) * 0.125);
        let crossovers = [high, mid, low].map(Crossover::scaled_phase);
        self.0.process(precision, &crossovers, gains, left, right);
    }
}
