//! HighImpact · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, console, math, noise};

// The overshooting attack and its per-update slew ceiling interact.
// Keep that branch on its design grid, with a full-band dry path.
type Clocked = airwindows_dsp::resample::Wet<State, 3, 2>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked,3,0b110>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    previous: [f64; 2],
    shape: airwindows_dsp::ramp::Gains<3>,
}

fn boost_attack(mut sample: f64, mut density: f64, amount: f64) -> f64 {
    while density > 1.0 {
        sample = clip::sine(sample * 1.57079633);
        density -= 1.0;
    }
    sample * (1.0 - amount) + clip::sine(sample * 1.57079633) * amount
}

fn add_sustain(x: f64, amount: f64) -> f64 {
    let phase = (x.abs() * 1.57079633).min(1.57079633);
    x * (1.0 - amount) + (1.0 - phase.cos()).copysign(x) * amount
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
        let [impact, trim, wet] = params.map(f64::from);
        let density = impact * 5.0;
        let amount = density / 5.0;
        let sustain = 1.0 - 1.0 / (1.0 + density * impact);
        // Crossing a whole stage abruptly inserts a complete sine shaper.
        // Ramp the effective stage count, including the partial last stage.
        let stages = (density.ceil() - 1.).max(0.) + amount;
        let target = [stages, sustain, 1.25 - amount];
        for (l, r) in left.iter_mut().zip(right) {
            let [density, sustain, threshold] = self.shape.follow(target, rate);
            let amount = density - (density.ceil() - 1.).max(0.);
            let input = self.noise.input(*l, *r);
            let shaped = std::array::from_fn(|i| {
                let attack = boost_attack(input[i], density, amount);
                let body = add_sustain(attack, sustain);
                let limited = console::channel::limit(body, self.previous[i], threshold);
                self.previous[i] = limited;
                limited * trim
            });
            let output = math::mix(input, shaped, wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
