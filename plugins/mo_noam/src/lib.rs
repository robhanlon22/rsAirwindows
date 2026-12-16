//! MoNoam · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise, routing};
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

const K_BYPASS: usize = 0;
const K_MONO: usize = 1;
const K_MONOR: usize = 2;
const K_MONOL: usize = 3;
const K_SIDE: usize = 4;
const K_SIDEM: usize = 5;
const K_SIDER: usize = 6;
const K_SIDEL: usize = 7;
#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

fn monitor(mode: usize, input: [f64; 2]) -> [f64; 2] {
    let [mid, side] = routing::sum_difference(input);
    let mono = mid / 2.0;
    let [a, b] = routing::decode(0.0, side);
    match mode {
        K_MONO => [mono; 2],
        K_MONOR => [0.0, mono],
        K_MONOL => [mono, 0.0],
        K_SIDE => [a, b],
        K_SIDEM => [-a, b],
        K_SIDER => [0.0, b],
        K_SIDEL => [-a, 0.0],
        _ => input,
    }
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mode = MODES.index(params[0]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = if mode == K_BYPASS {
                [*l, *r]
            } else {
                self.noise.input(*l, *r)
            };
            [*l, *r] = self.noise.output(monitor(mode, input), precision);
        }
    }
}
