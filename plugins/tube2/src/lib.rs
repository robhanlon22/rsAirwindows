//! Tube2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    console::{Average, curve::Tube},
    math, noise,
};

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
    noise: noise::Stereo,
    pre: Average,
    post: Average,
    previous: [f64; 2],
}

fn asymmetric(sample: f64, pad: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0) / pad;
    let sharpen = if x < 0.0 {
        1.0 + (-x).sqrt()
    } else {
        1.0 - x.sqrt()
    };
    (x - x * x.abs() * sharpen * 0.25) * pad
}

fn limit_slew(sample: f64, previous: &mut f64, smooth: bool, amount: f64) -> f64 {
    let delta = *previous - sample;
    let x = if smooth {
        (sample + *previous) * 0.5
    } else {
        sample
    };
    *previous = sample;
    let slew = if delta > 0.0 {
        1.0 + delta.sqrt() * 0.5
    } else {
        1.0 - (-delta).sqrt() * 0.5
    };
    let shaped = x - x * x.abs() * slew * amount;
    shaped.clamp(-0.52, 0.52) * 1.923076923076923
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
        let oversampled = math::scale(rate) > 1.9;
        let gain = f64::from(params[0]);
        let tube = Tube::new(params[1], 9.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let input = input.map(|x| x * gain);
            let filtered = if oversampled {
                self.pre.push(input)
            } else {
                input
            };
            let driven = filtered.map(|x| asymmetric(x, f64::from(tube.order)));
            let shaped = driven.map(|x| tube.saturate(x));
            let output = if oversampled {
                self.post.push(shaped)
            } else {
                shaped
            };
            let output = std::array::from_fn(|i| {
                limit_slew(
                    output[i],
                    &mut self.previous[i],
                    oversampled,
                    tube.attenuation,
                )
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
