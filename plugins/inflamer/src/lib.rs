//! Inflamer · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, bit_shift, noise};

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
}

fn inflame(x: f64, [negative, positive]: [f64; 2]) -> f64 {
    let square = x.powf(2.0);
    let plus = x * 2.0 - square;
    let minus = x + x.powf(3.0) * 0.25 - (square + x.powf(4.0)) * 0.0625;
    plus * positive + minus * negative
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, curve, effect] = params;
        let gain = bit_shift::gain(bit_shift::volume_steps(drive) + 1);
        let balance = bit_shift::pan(1, curve);
        let wet = f64::from(effect);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| inflame(x * gain, balance) * wet + x * (1.0 - wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
