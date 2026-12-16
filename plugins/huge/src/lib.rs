//! Huge · Airwindows (MIT)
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

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

struct Channel {
    previous: [f64; 6],
    limits: [f64; 6],
    last: f64,
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            previous: [0.0; 6],
            limits: [1.0; 6],
            last: 0.0,
        }
    }
}

fn odd_harmonics(dry: f64) -> [f64; 6] {
    // Limit only the Chebyshev generator. Higher powers grow rapidly
    // outside its domain, but the dry contribution must stay intact.
    let x = dry.clamp(-1.0, 1.0);
    let in_p3 = x * x * x;
    let out_p3 = (4.0 * in_p3 - 3.0 * x) * -0.36;
    let in_p5 = in_p3 * x * x;
    let out_p5 = (16.0 * in_p5 - 20.0 * in_p3 + 5.0 * x) * 0.2025;
    let in_p7 = in_p5 * x * x;
    let out_p7 = (64.0 * in_p7 - 112.0 * in_p5 + 56.0 * in_p3 - 7.0 * x) * -0.1444;
    let in_p9 = in_p7 * x * x;
    let out_p9 = (256.0 * in_p9 - 576.0 * in_p7 + 432.0 * in_p5 - 120.0 * in_p3 + 9.0 * x) * 0.1225;
    let in_p11 = in_p9 * x * x;
    let out_p11 = (1024.0 * in_p11 - 2816.0 * in_p9 + 2816.0 * in_p7 - 1232.0 * in_p5
        + 220.0 * in_p3
        - 11.0 * x)
        * -0.1024;
    let in_p13 = in_p11 * x * x;
    let out_p13 = (4096.0 * in_p13 - 13312.0 * in_p11 + 16640.0 * in_p9 - 9984.0 * in_p7
        + 2912.0 * in_p5
        - 364.0 * in_p3
        + 13.0 * x)
        * 0.09;
    [out_p3, out_p5, out_p7, out_p9, out_p11, out_p13]
}

impl Channel {
    fn limit_by_slew(&mut self, harmonics: [f64; 6], threshold: f64, step: f64) {
        for (i, harmonic) in harmonics.iter().enumerate() {
            let slew = (*harmonic - self.previous[i]).abs();
            self.limits[i] += if slew < threshold { step } else { -step };
        }
        self.previous = harmonics;
        // A recovered harmonic opens all the lower orders. An overload
        // suppresses that harmonic and every order above it.
        if let Some(i) = self.limits.iter().rposition(|&x| x > 1.0) {
            self.limits[..=i].fill(1.0);
        }
        if let Some(i) = self.limits.iter().position(|&x| x < 0.0) {
            self.limits[i..].fill(0.0);
        }
    }

    fn enhance(&mut self, dry: f64, threshold: f64, step: f64) -> f64 {
        let harmonics = odd_harmonics(dry);
        self.limit_by_slew(harmonics, threshold, step);
        let mut sum = harmonics[0] * self.limits[0];
        for (value, limit) in harmonics.into_iter().zip(self.limits).skip(1) {
            sum += value * limit;
        }
        let previous = std::mem::replace(&mut self.last, sum);
        dry + (sum + previous) * 0.5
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
        let [drive, nasty] = params.map(f64::from);
        let threshold = nasty * 0.05 + 0.05;
        let step = threshold * 8.0 / math::scale(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                self.channels[i].enhance(input[i] * drive, threshold, step)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
