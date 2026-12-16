//! SampleUndelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, MonoKernel,
    delay::{Line, Tap},
};
use metadata::{milliseconds, samples};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<airwindows_dsp::Dual<State>, _>(metadata::METADATA);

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
    // Host compensation subtracts 50 ms, giving the dial its negative range.
    let [coarse, fine, fraction, mix] = params.map(f64::from);
    let delayed = (50.0 + milliseconds(coarse)) * (44.1 * airwindows_dsp::math::scale(rate));
    let wet = f64::from((mix * 2.0 - 1.0) as f32);
    Tap::new(delayed + samples(fine), fraction, wet)
}

struct State(Line);

impl Default for State {
    fn default() -> Self {
        Self(Line::new(123456789))
    }
}

impl MonoKernel<4> for State {
    fn reset(&mut self) {
        self.0.reset(123456789);
    }

    fn render_mono(
        &mut self,
        _precision: airwindows_dsp::Precision,
        rate: f64,
        params: &[f32; 4],
        samples: &mut [f64],
    ) {
        let tap = delay_tap(params, rate);
        // This AU-only processor always uses its native output dither.
        for x in samples {
            *x = self.0.process(*x, &tap, airwindows_dsp::Precision::Single);
        }
    }
}
