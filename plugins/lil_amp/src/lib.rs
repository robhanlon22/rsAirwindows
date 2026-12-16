//! LilAmp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, convolution::cabinets, filters::sections::AmpUltrasonic,
    guitar::amp, noise,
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

struct Settings {
    combo: amp::ComboSettings,
    output: f64,
}

#[derive(Debug, Default)]
struct Channel {
    combo: amp::Combo,
    previous: f64,
}

impl State {
    fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], settings: &Settings) -> [f64; 2] {
        let mut bias = [amp::Bias::default(); 2];
        let mut frame = self.ultrasonic.stage(0, dry);
        for ch in 0..2 {
            frame[ch] = self.channels[ch]
                .combo
                .input(frame[ch], &mut bias[ch], &settings.combo);
        }
        frame = self.ultrasonic.stage(1, frame);
        for ch in 0..2 {
            frame[ch] = self.channels[ch]
                .combo
                .preamp(frame[ch], &mut bias[ch], &settings.combo);
        }
        frame = self.ultrasonic.stage(2, frame);
        for ch in 0..2 {
            frame[ch] = self.channels[ch]
                .combo
                .power(frame[ch], bias[ch], &settings.combo);
        }
        frame = self
            .ultrasonic
            .stage(3, frame)
            .map(|x| (x * settings.output).sin());
        frame = self.ultrasonic.stage(4, frame);
        for ch in 0..2 {
            frame[ch] = amp::randomize(
                &mut self.channels[ch].previous,
                frame[ch],
                random[ch] * 0.034,
                settings.output,
            );
        }
        self.ultrasonic.stage(5, frame)
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
    cabinets: amp::Cabinets<{ cabinets::SMALL_COMBO.len() }>,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, tone, output, wet] = params.map(f64::from);

        let settings = Settings {
            combo: amp::ComboSettings {
                drive: gain * 6.0,
                trim: tone,
                // This model computes the original tone coefficient in single precision.
                eq: f64::from(params[1] / rate as f32 * 22050.0f32),
                skew_level: tone.powf(2.0) * output,
            },
            output,
        };

        let mix = amp::Mix {
            response: cabinets::SMALL_COMBO,
            variation: [0.085; 2],
            output,
            wet,
        };
        self.ultrasonic.tune(amp::cutoff(tone, rate));
        self.cabinets.configure(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let random = amp::fractions(&self.noise);
            let driven = self.amplify(dry, random, &settings);
            let frame = self.cabinets.process(dry, driven, random, &mix);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
