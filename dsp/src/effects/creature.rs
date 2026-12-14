//! Creature · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Creature",
    "rscrea",
    &[
        Parameter::new("Drive", 0.26),
        Parameter::new("Depth", 0.26),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

struct State {
    channels: [[f64; 102]; 2],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            channels: [[0.0; 102]; 2],
            noise: Default::default(),
        }
    }
}

fn cascade(mut sample: f64, stages: &mut [f64], drive: f64) -> f64 {
    for stage in stages.iter_mut() {
        sample = (*stage + (*stage - sample).sin() * 0.5) * drive;
        *stage = sample * 0.5;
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
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, depth, mix] = params.map(f64::from);
        let drive = 1.0 - (1.0 - drive).powf(5.0);
        let stages = (depth.powf(2.0) * 32.0 * crate::math::scale(rate).sqrt() + 1.0) as usize;
        let wet = mix * 2.0 - 1.0;
        let dry = (2.0 - mix * 2.0).min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let signal = cascade(input[i], &mut self.channels[i][..stages], drive);
                signal * wet + input[i] * dry
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
