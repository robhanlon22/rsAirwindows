//! SampleDelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel,
    delay::{Line, Tap},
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

fn delay_tap(params: &[f32; 4], rate: f64) -> Tap {
    // Keep both controls fractional until the tap floors their sum.
    let [coarse, fine, fraction, mix] = params.map(f64::from);
    let samples = coarse * (4410.0 * airwindows_dsp::math::scale(rate)) + fine * 10.0;
    Tap::new(samples, fraction, mix * 2.0 - 1.0)
}

struct State {
    left: Line,
    right: Line,
}

impl Default for State {
    fn default() -> Self {
        Self {
            left: Line::new(123456789),
            right: Line::new(987654321),
        }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.left.reset(123456789);
        self.right.reset(987654321);
    }

    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let tap = delay_tap(params, rate);
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.process(*l, &tap, precision);
            *r = self.right.process(*r, &tap, precision);
        }
    }
}
