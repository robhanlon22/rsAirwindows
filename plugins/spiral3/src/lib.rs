//! Spiral3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::purest, noise};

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
    drive: purest::Fader,
    trim: purest::Fader,
    compensation: [purest::Compensation; 2],
}

fn spiral(x: f64) -> f64 {
    if x == 0.0 {
        return x;
    }
    let x = x.clamp(-1.0, 1.0) * 1.0795;
    purest::channel(x * x.abs()) / x.abs()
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
        let &[drive, smooth, trim] = params;
        let timing = purest::timing(rate, smooth);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let drive = self.drive.gain(&timing, f64::from(drive) * 10.0) * 0.5;
            let trim = self.trim.gain(&timing, f64::from(trim)) * 0.5;
            let output = std::array::from_fn(|i| {
                let x = input[i] * drive;
                self.compensation[i].apply(x, spiral(x)) * trim
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
