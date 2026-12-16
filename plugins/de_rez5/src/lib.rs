//! DeRez5 · Airwindows (MIT)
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

use airwindows_dsp::de_rez::{Interpolator, Tone};
#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}
struct Channel {
    points: Interpolator,
    step: f64,
    last: f64,
    duration: f64,
    rising: bool,
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            points: Default::default(),
            step: 1.0,
            last: 0.0,
            duration: 1.0,
            rising: false,
        }
    }
}
impl Channel {
    fn process(&mut self, x: f64, tone: &Tone, rate: f64, trim: f64, width: f64) -> f64 {
        let rising = x > self.last;
        if rising == self.rising {
            self.duration += rate + trim;
        } else {
            self.duration = trim + 1.0;
        }
        self.rising = rising;
        self.last = x;
        self.points.process(x, tone, |points, input| {
            if rate + trim <= 0.0 {
                return input;
            }
            if points.advance(input, self.step) {
                let period = if rate < 0.999999 {
                    (1.0 / (1.0 - rate)).trunc()
                } else {
                    999999.0
                };
                self.step = 0.99999999 / period.min(self.duration.trunc()).max(1.0);
            }
            points.interpolate(width)
        })
    }
}
impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_derez,
            control_trim,
            control_square,
            control_bright,
            control_bassis,
            control_output,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let tone = Tone::new(control_bright, control_bassis, overallscale);
        let output = f64::from(control_output);
        let apply_derez: f64 = 1.0 - f64::powf(f64::from(control_derez), 2.0 + overallscale);
        let trim_derez: f64 = (1.0 - f64::from(control_trim)) * 16.0 * overallscale;
        let square: f64 = 1.0 - f64::powf(f64::from(control_square), 3.0);

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|i| {
                self.channels[i].process(dry[i], &tone, apply_derez, trim_derez, square) * output
            });
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        }
    }
}
