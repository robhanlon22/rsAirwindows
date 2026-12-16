//! BitGlitter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, de_rez, math, noise};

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
struct Hold {
    position: f64,
    value: f64,
}
impl Hold {
    fn sample(&mut self, x: f64, rate: f64, resolution: f64) -> f64 {
        self.position += rate;
        let mut output = self.value;
        if self.position > 1.0 {
            self.position -= 1.0;
            // BitGlitter's other interpolation tap stays at zero.
            self.value = x * (1.0 - self.position);
            output = output * 0.5 + self.value * 0.5;
        }
        let rounded = de_rez::round_away(output, resolution) * (1.0 - resolution);
        if rounded.abs() < resolution {
            0.0
        } else {
            rounded
        }
    }
}
#[derive(Default)]
struct Channel {
    previous: f64,
    full: Hold,
    half: Hold,
    output: f64,
}
impl Channel {
    fn crush(&mut self, x: f64, rates: [f64; 2], wet: f64) -> f64 {
        let limited = x.clamp(-1.0, 1.0) * 1.2533141373155;
        let shaped =
            (limited * limited.abs()).sin() / if limited == 0.0 { 1.0 } else { limited.abs() };
        let halfway = (shaped + self.previous) / 2.0;
        self.previous = shaped;
        let full = self.full.sample(shaped, rates[0], 0.0016666666666667);
        let half = self.half.sample(halfway, rates[1], 0.0026666666666667);
        let crushed = (full + half) / 2.0;
        let previous = std::mem::replace(&mut self.output, crushed);
        crushed * (1.0 - wet / 2.0) + previous * (wet / 2.0)
    }
}
#[derive(Default)]
struct State {
    channels: [Channel; 2],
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
            control_input,
            control_glitter,
            control_output,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let mut factor = f64::from(control_glitter) + 1.0;
        factor = f64::powf(factor, 7.0) + 2.0;
        let divvy: i32 = (factor * overallscale) as i32;
        let rate_a: f64 = 1.0 / f64::from(divvy);
        let rate_b: f64 = 1.61803398875 / f64::from(divvy);
        let ingain = f64::powf(10.0, (f64::from(control_input) * 36.0 - 18.0) / 14.0);
        let outgain = f64::powf(10.0, (f64::from(control_output) * 36.0 - 18.0) / 14.0);
        let wet = f64::from(control_dry_wet);

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|i| {
                let x = self.channels[i].crush(dry[i] * ingain, [rate_a, rate_b], wet) * outgain;
                if wet < 1.0 {
                    dry[i] * (1.0 - wet) + x * wet
                } else {
                    x
                }
            });
            [*l, *r] = self.noise.output(processed, precision);
        }
    }
}
