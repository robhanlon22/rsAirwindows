//! Loud · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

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
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_output_level, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let boost = f64::powf(f64::from(control_boost) + 1.0, 5.0);
        let output = f64::from(control_output_level);
        let wet = f64::from(control_dry_wet);

        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let process = |x: f64, previous: &mut f64| {
                let shaped = limit_slew(x * boost, previous, overallscale) * output;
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

fn limit_slew(x: f64, previous: &mut f64, scale: f64) -> f64 {
    let limit = |headroom: f64| (headroom * 1.2566108).clamp(0.0, 3.141527).sin() * scale;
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
