//! SmoothEQ2 · Airwindows (MIT)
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

use airwindows_dsp::filters::crossover::{Crossover, OnePole, Tuning, cubic_gain, pole};

#[derive(Default)]
struct State {
    stages: [Crossover<3>; 3],
    finish: OnePole<3>,
    noise: noise::Stereo,
}
impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[treble, high_mid, low_mid, bass, a, b, c, d] = params;
        let levels = [treble, high_mid, low_mid].map(cubic_gain);
        let bass = cubic_gain(bass);
        let [a, b, c, d] = [a, b, c, d].map(|x| f64::from(x) - 0.5);
        let high = 0.75 + (a + a + a + b) * 0.125;
        let low = 0.25 + (c + d + d + d) * 0.125;
        let mid = high * 0.5 + low * 0.5 + (b + c) * 0.125;
        let frequencies = [high, mid, low].map(|f| f.powf(3.0) * 20000.0 / rate);
        let poles = frequencies.map(pole);
        let widths = [b - a, c - b, d - c].map(|diff| (1.0 + diff).clamp(0.125, 4.0));
        let tuning = [2.2469796, 0.80193774, 0.55495813].map(|q| {
            Tuning::new(
                frequencies.map(|f| f.clamp(0.00025, 0.4999)),
                widths.map(|w| q * w),
            )
        });
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (stage, coefficients) in self.stages.iter_mut().zip(&tuning) {
                frame = stage.split_bounded(frame, coefficients).mix(levels, bass);
            }
            frame = self.finish.split(frame, poles).mix(levels, bass);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
