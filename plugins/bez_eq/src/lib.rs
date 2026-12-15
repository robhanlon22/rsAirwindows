//! BezEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BezEQ",
    "rsbzeq",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("x", 0.618),
        Parameter::new("Mid", 0.5),
        Parameter::new("x", 0.382),
        Parameter::new("Bass", 0.5),
    ],
);

use airwindows_dsp::bez_eq::Interpolator;

#[derive(Default)]
struct State {
    mid: Interpolator,
    bass: Interpolator,
    noise: noise::Stereo,
}

fn interval(frequency: f64, floor: f64) -> f64 {
    1.0 / (1.0 / frequency.clamp(floor, 1.0)).floor()
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, upper, mid, lower, bass] = params.map(f64::from);
        let [treble, mid, bass] = [treble, mid, bass].map(|gain| {
            let gain = gain * 2.0;
            gain * gain
        });
        let scale = math::scale(rate);
        let upper = interval(upper / scale, 0.01);
        let lower = interval(lower.powf(4.0) / scale, 0.0001);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            // Both curves sample the original signal, at different intervals.
            let middle = self.mid.sample::<false>(input, upper, 1.0);
            let low = self.bass.sample::<false>(input, lower, 1.0);
            let frame = std::array::from_fn(|i| {
                low[i] * bass + (middle[i] - low[i]) * mid + (input[i] - middle[i]) * treble
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
