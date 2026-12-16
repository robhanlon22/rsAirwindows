//! Creature · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, stages::Depth};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Creature",
    "rscrea",
    &[
        Parameter::new("Drive", 0.26),
        Parameter::new("Depth", 0.26),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

// One base stage plus 32 * sqrt(192000 / 44100) at maximum depth.
const MAX_STAGES: usize = 67;

struct State {
    depth: Depth<MAX_STAGES>,
    channels: [[f64; MAX_STAGES]; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            depth: Depth::default(),
            channels: [[0.0; MAX_STAGES]; 2],
            noise: Default::default(),
        }
    }
}

fn cascade(mut sample: f64, stages: &mut [f64], drive: f64) -> f64 {
    for stage in stages.iter_mut() {
        sample = (*stage + (*stage - sample).sin() * 0.5) * drive;
        // Without a noise floor each feedback stage must decay to zero.
        *stage = noise::flush_tiny(sample * 0.5);
    }
    if stages.len() % 2 == 1 {
        -sample
    } else {
        sample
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
        let [drive, depth, mix] = params.map(f64::from);
        let drive = 1.0 - (1.0 - drive).powf(5.0);
        let stages = (depth.powf(2.0) * 32.0 * math::scale(rate).sqrt() + 1.0) as usize;
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        self.depth.advance(stages, left.len(), |i| {
            for channel in &mut self.channels {
                channel[i] = 0.;
            }
        });
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let frame = std::array::from_fn(|i| {
                let signal = cascade(input[i], &mut self.channels[i][..stages], drive);
                signal * wet + input[i] * dry
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
