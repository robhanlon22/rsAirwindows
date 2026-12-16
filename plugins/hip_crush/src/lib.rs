//! HipCrush · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, filters::crush, noise};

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

#[derive(Debug, Default)]
struct State {
    bands: crush::Bank<3>,
    noise: noise::Stereo,
}
impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[hf, hi, hc, mf, mid, mc, lf, lo, lc, wet] = params;
        let wet = f64::from(wet);
        let band = |freq: f32, level: f32, amount: f32, span: f64, base: f64, min: f64| {
            let frequency = (f64::from(freq).powf(3.0) * span + base) / sample_rate;
            [frequency.max(min), f64::from(level), f64::from(amount)]
        };
        self.bands.tune([
            band(hf, hi, hc, 16000.0, 1000.0, 0.0001),
            band(mf, mid, mc, 7000.0, 300.0, 0.0001),
            band(lf, lo, lc, 3000.0, 20.0, 1e-5),
        ]);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let crushed = self.bands.process(dry, [*l, *r]);
            let frame = std::array::from_fn(|i| dry[i] * (1.0 - wet) + crushed[i] * wet);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
