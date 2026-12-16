//! Hypersoft · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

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
    previous: [f64; 2],
}

fn taper(value: f64) -> f64 {
    let gain = value * 2.0;
    if gain > 1.0 {
        gain * gain
    } else {
        1.0 - (1.0 - gain).powf(2.0)
    }
}

fn harmonics(x: f64, previous: f64, stages: i32, brightness: f64) -> f64 {
    let mut sample = x.sin();
    sample += (sample * 2.0).sin() / 2.0;
    for order in 2..stages {
        let n = f64::from(order);
        let change = ((sample - previous) * brightness * (n * n)).abs();
        sample += (sample * n).sin() / n.powf(3.0) * (1.0 - change).max(0.0);
    }
    sample
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, depth, bright, pad] = params.map(f64::from);
        let gain = taper(drive);
        let trim = taper(pad) * 0.68;
        let stages = (depth * 12.0) as i32 + 2;
        let brightness = (1.0 - bright) * 0.15;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            self.previous = std::array::from_fn(|i| {
                harmonics(input[i] * gain, self.previous[i], stages, brightness)
            });
            let output = self.previous.map(|x| x * trim);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
