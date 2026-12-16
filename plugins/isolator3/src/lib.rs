//! Isolator3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, clip, filters::sections::IsolatorBank, math, noise, ramp,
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

#[derive(Debug, Default)]
struct State {
    lower: IsolatorBank,
    upper: IsolatorBank,
    clip_l: clip::ClipOnly2,
    clip_r: clip::ClipOnly2,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [iso, q] = params.map(f64::from);
        let lower = ((iso * 2.0 - 1.0) * (1.0 - q) + iso * q).max(0.0);
        let upper = (iso * 2.0 * (1.0 - q) + iso * q).min(1.0);
        let exponent = 2.0 * math::scale(sample_rate).sqrt();
        let cutoff = |position: f64| (position.powf(exponent) * 0.4999).max(0.00025);
        self.lower.tune(cutoff(lower), 1.0);
        self.upper.tune(cutoff(upper), 1.0);

        for (l, r, ramp) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            let bass = self.lower.filter(dry, ramp);
            self.lower.bound::<4096>();
            let above_lower = std::array::from_fn(|i| dry[i] - bass[i]);
            let [low_l, low_r] = self.upper.filter(above_lower, ramp);
            self.upper.bound::<4096>();
            let clipped = [self.clip_l.process(low_l), self.clip_r.process(low_r)];
            [*l, *r] = self.noise.output(clipped, precision);
        }
    }
}
