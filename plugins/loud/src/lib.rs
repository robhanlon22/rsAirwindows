//! Loud · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

// Above the input threshold the allowed step can be zero, so
// changing how often the signal crosses it changes the entire trajectory.
// Preserve the original nonlinear feedback on the wet signal only.
type Clocked = airwindows_dsp::resample::Wet<State, 3, 2>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::distortion::Smoothed<Clocked, 3>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    last_sample_r: f64,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_output_level, control_dry_wet] = params;
        let boost = f64::powf(f64::from(control_boost) + 1.0, 5.0);
        let output = f64::from(control_output_level);
        let wet = f64::from(control_dry_wet);

        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.high_gain_input(*l, *r);
            let process = |x: f64, previous: &mut f64| {
                let shaped = limit_slew(x * boost, previous) * output;
                if wet < 1.0 {
                    x * (1.0 - wet) + shaped * wet
                } else {
                    shaped
                }
            };
            [*l, *r] = self.noise.output(
                [
                    process(a, &mut self.last_sample_l),
                    process(b, &mut self.last_sample_r),
                ],
                precision,
            );
        }
    }
}

fn limit_slew(x: f64, previous: &mut f64) -> f64 {
    let limit = |headroom: f64| (headroom * 1.2566108).clamp(0.0, 3.141527).sin();
    let change = x - *previous;
    let change = if change > 0.0 {
        change.min(limit(1.0 - x))
    } else if change < 0.0 {
        change.max(-limit(x + 1.0))
    } else {
        change
    };
    *previous += change;
    *previous
}
