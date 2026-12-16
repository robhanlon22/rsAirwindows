//! DeRez4 · Airwindows (MIT)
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

use airwindows_dsp::de_rez::{Clock, Interpolator, Tone};
#[derive(Default)]
struct State {
    channels: [Interpolator; 2],
    noise: noise::Stereo,
}
impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_down_rez,
            control_bright,
            control_bassis,
            control_output,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let tone = Tone::new(control_bright, control_bassis, overallscale);
        let output = f64::from(control_output);
        let clock = Clock::new(f64::from(control_down_rez).powf(2.0 + overallscale));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|i| {
                self.channels[i].process(dry[i], &tone, |points, x| {
                    points.advance(x, clock.step);
                    if clock.step > 0.0 {
                        points.interpolate(clock.trim) / clock.trim
                    } else {
                        0.0
                    }
                }) * output
            });
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        }
    }
}
