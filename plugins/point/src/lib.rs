//! Point · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Point",
    "rspoit",
    &[
        Parameter::new("Input Trim", 0.5)
            .linear(-12.0, 12.0)
            .unit("dB"),
        Parameter::new("Point", 0.5).linear(-1.0, 1.0),
        Parameter::new("Reaction Speed", 0.5),
    ],
);

#[derive(Default)]
struct Envelope {
    fast: f64,
    slow: f64,
}
impl Envelope {
    fn shape(&mut self, x: f64, fast: f64, slow: f64) -> f64 {
        self.fast = (self.fast + x.abs() / fast) / (1.0 + 1.0 / fast);
        self.slow = (self.slow + x.abs() / slow) / (1.0 + 1.0 / slow);
        if self.slow > 0.0 {
            x * (self.fast / self.slow)
        } else {
            0.0
        }
    }
}
#[derive(Default)]
struct State {
    noise: noise::Stereo,
    lanes: [[Envelope; 2]; 2],
    lane: usize,
}
impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input_trim, control_point, control_reaction_speed] = params;
        let overallscale = math::scale(sample_rate);
        let gaintrim = f64::powf(10.0, (f64::from(control_input_trim) * 24.0 - 12.0) / 20.0);
        let mut nib_div: f64 = 1.0 / f64::powf(f64::from(control_reaction_speed) + 0.2, 7.0);
        nib_div /= overallscale;

        let nob_div: f64 = if f64::from(control_point) * 2.0 - 1.0 > 0.0 {
            nib_div / (1.001 - (f64::from(control_point) * 2.0 - 1.0))
        } else {
            nib_div * (1.001 - f64::powf((f64::from(control_point) * 2.0 - 1.0) * 0.75, 2.0))
        };

        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            let [a, b] = &mut self.lanes[self.lane];
            self.lane ^= 1;
            [*l, *r] = self.noise.output(
                [
                    a.shape(x * gaintrim, nib_div, nob_div),
                    b.shape(y * gaintrim, nib_div, nob_div),
                ],
                precision,
            );
        }
    }
}
