//! Floor · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [[f64; 5]; 2],
    noise: noise::Stereo,
}

fn shape_low(mut x: f64, stages: &mut [f64; 5], amount: f64, trim: f64, rate: f64) -> f64 {
    const TIGHT: f64 = -1.0 / 3.0;
    for low in stages {
        let offset = (1.0 + TIGHT + (1.0 - x.abs()) * TIGHT).clamp(0.0, 1.0);
        let cutoff = offset * amount;
        let bass = math::Lowpass::new(cutoff, rate).process(low, x);
        x -= bass;
        // These are successive operations. Large negative values may
        // cross zero on the first sine and go through the second as well.
        let mut shaped = bass;
        if shaped < 0.0 {
            shaped = -(-shaped * 1.5707963267949).sin();
        }
        if shaped > 0.0 {
            shaped = (shaped * 1.5707963267949).sin();
        }
        x += shaped - bass;
        x *= trim;
    }
    x
}
fn drive(x: f64, density: f64) -> f64 {
    let x = x.clamp(-1.0, 1.0);
    let curve = (x.abs() * 1.57079633).sin() * 1.57079633;
    let gain = (x.abs() * (1.0 - density) + curve * density).sin() * density;
    if x > 0.0 {
        x * (1.0 - density) + gain
    } else {
        x * (1.0 - density) - gain
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [floor, density, wet] = params.map(f64::from);
        let level = floor.powf(2.0) / 4.0;
        let trim = 1.0 + level;
        let amount = (level * 2.0).clamp(0.0, 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                drive(
                    shape_low(dry[ch], &mut self.channels[ch], amount, trim, rate),
                    density,
                )
            });
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}
