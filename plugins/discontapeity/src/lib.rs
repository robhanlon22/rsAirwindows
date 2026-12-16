//! Discontapeity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, noise, propagation::Discontinuity};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    heads: [Discontinuity<256>; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        for head in &mut self.heads {
            head.reset();
        }
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let more = f64::from(params[0]);
        let drive = ((more * 0.42).powf(3.0) * math::scale(sample_rate)).max(1e-5);
        let gain = more * 1.4152481 + 1.2;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let delayed = self.heads[i].process_scaled(dry[i] * drive, drive);
                clip::soft_saturate(delayed / drive * gain) * 0.9239
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
