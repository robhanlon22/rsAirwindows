//! SubTight · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, bass, math, noise, stages::Depth};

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

#[derive(Default)]
struct State {
    depth: Depth<16>,
    sub: [[f64; 16]; 2],
    noise: noise::Stereo,
}

impl State {
    fn set_depth(&mut self, stages: usize, frames: usize) {
        let previous = self.depth.active_count();
        self.depth.advance(stages, frames, |i| {
            for channel in &mut self.sub {
                channel[i] = 0.;
            }
        });
        // At low levels each extra pole doubles the gain near DC.
        // Trim already compensates new input. Scale the history as well,
        // without boosting it when the slope gets shallower.
        if previous > 0 && stages > previous {
            let divisor = f64::from(1u32 << (stages - previous));
            for channel in &mut self.sub {
                for sample in &mut channel[..stages] {
                    *sample /= divisor;
                }
            }
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [trim, steep] = params.map(f64::from);
        let slope = steep.powf(2.0);
        let stages = ((slope * 16.0) as usize).max(1);
        let trim = (trim * 0.3 + slope * 0.2).powf(stages as f64) / math::scale(rate);
        self.set_depth(stages, left.len());
        let gain = if stages % 2 == 1 { -16. } else { 16. };
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let sub = bass::extract(input[i] * trim, &mut self.sub[i][..stages]);
                input[i] - sub * gain
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
