//! ADClip8 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};
use metadata::MODES;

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

use airwindows_dsp::clip::{Curve, Lookahead};
const SHAPE: Curve = Curve {
    threshold: 1.618033988749894,
    edge: 1.0,
    sustain: 0.618033988749894,
    hardness: 0.618033988749894,
    softness: 0.381966011250105,
};

#[derive(Default)]
struct State {
    stages: [[Lookahead; 8]; 2],
    noise: noise::Stereo,
}

fn limit_slew(x: f64, previous: f64) -> f64 {
    let mut x = x.clamp(-4.0, 4.0);
    if x - previous > SHAPE.hardness {
        x = previous + SHAPE.hardness;
    }
    if x - previous < -SHAPE.hardness {
        x = previous - SHAPE.hardness;
    }
    x
}
fn cascade(input: f64, stages: &mut [Lookahead], gain: f64, mode: usize) -> f64 {
    let mut x = input * SHAPE.threshold;
    let overshoot = ((x * gain).abs() - SHAPE.threshold).max(0.0);
    for stage in stages {
        let limited = limit_slew(x * gain, stage.previous());
        x = stage.soft_clip(limited, SHAPE, Precision::Double);
    }
    match mode {
        1 => x / gain,
        2 => overshoot,
        _ => x,
    }
}
impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_ceiling, control_mode] = params;

        let mode = MODES.index(control_mode);
        let depth = mode.saturating_sub(1).max(1);
        let boost = 10.0_f64.powf(f64::from(control_boost) * 18.0 / 20.0);
        let gain = (boost - 1.0) / depth as f64 + 1.0;
        let ceiling = (1.0 + f64::from(control_ceiling) * 0.23594733) * 0.5;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                cascade(dry[i], &mut self.stages[i][..depth], gain, mode) * ceiling
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
