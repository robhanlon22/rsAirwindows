//! Mono and stereo editions share controls and an envelope per frame.
//! Mono descriptors run two independent one-channel instances via Dual.
use crate::{Kernel, MonoKernel, Precision, math::peak, noise};

pub mod butter;
pub mod classic;
pub mod curve;
pub mod dub;
pub mod dynamics;
pub mod orbit_kick;
pub mod podcast;
pub mod pop;
pub mod pressure;
pub mod pyewacket;
pub mod soft_gate;
pub mod squish;
pub mod surge;

pub trait Dynamics<const P: usize>: Default + Send {
    type Settings;
    const DECORRELATE: bool = false;
    const HIGH_GAIN: bool = false;
    fn begin_block<const N: usize>(&mut self, _channels: [&[f64]; N]) {}
    /// Track the input before replacing near-zero samples with noise.
    fn observe_input<const N: usize>(&mut self, _raw: [f64; N]) {}
    fn prepare<const N: usize>(&mut self, rate: f64, params: &[f32; P]) -> Self::Settings;
    fn process<const N: usize>(&mut self, dry: [f64; N], settings: &Self::Settings) -> [f64; N];
}

// A few mono plug-ins store the transformed control as a float.
fn control<const N: usize>(value: f64) -> f64 {
    if N == 1 {
        f64::from(value as f32)
    } else {
        value
    }
}

#[derive(Debug, Default)]
pub struct Stereo<T> {
    processor: T,
    noise: noise::Stereo,
}

impl<T: Dynamics<P>, const P: usize> Kernel<P> for Stereo<T> {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; P],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.processor.begin_block([&*left, &*right]);
        let settings = self.processor.prepare::<2>(rate, params);
        for (l, r) in left.iter_mut().zip(right) {
            self.processor.observe_input([*l, *r]);
            let dry = if T::HIGH_GAIN {
                self.noise.high_gain_input(*l, *r)
            } else {
                self.noise.input(*l, *r)
            };
            let frame = self.processor.process(dry, &settings);
            [*l, *r] = if T::DECORRELATE {
                self.noise.output_decorrelated(frame, precision)
            } else {
                self.noise.output(frame, precision)
            };
        }
    }
}

#[derive(Debug)]
pub struct Mono<T> {
    processor: T,
    seed: u32,
}
impl<T: Default> Default for Mono<T> {
    fn default() -> Self {
        Self {
            processor: T::default(),
            seed: 123_456_789,
        }
    }
}
impl<T: Dynamics<P>, const P: usize> MonoKernel<P> for Mono<T> {
    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; P],
        samples: &mut [f64],
    ) {
        self.processor.begin_block([&*samples]);
        let settings = self.processor.prepare::<1>(rate, params);
        for sample in samples {
            self.processor.observe_input([*sample]);
            let input = if T::HIGH_GAIN {
                noise::high_gain_denormal(*sample, self.seed)
            } else {
                noise::denormal(*sample, self.seed)
            };
            let [mut output] = self.processor.process([input], &settings);
            // The original mono editions dither on both host paths.
            noise::xorshift(&mut self.seed);
            noise::dither(
                &mut output,
                self.seed,
                if T::DECORRELATE { 3.553e-44 } else { 5.5e-36 },
            );
            *sample = output;
        }
    }
}
