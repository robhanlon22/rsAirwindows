//! LeadAmp · Airwindows (MIT)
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
    drives: [(f64, f64); 11],
    eq: f64,
    tone_eq: f64,
    speaker_eq: f64,
    bleed: f64,
    taps: [usize; 3],
    gain: f64,
    output: f64,
}

#[derive(Debug, Default)]
struct Channel {
    valves: [amp::Valve; 11],
    tone: f64,
    speaker: amp::Speaker,
    previous: f64,
}

impl Channel {
    fn power(&mut self, x: f64, random: f64, settings: &Settings) -> f64 {
        let filtered = amp::lowpass(&mut self.tone, x, settings.tone_eq);
        let mut out =
            self.speaker
                .bleed(filtered, settings.speaker_eq, settings.bleed, settings.taps);

        out += self.speaker.bass(out, settings.speaker_eq) * settings.gain;
        out = amp::saturate(out, settings.output);
        amp::randomize(&mut self.previous, out, random * 0.084, settings.output)
    }
}

impl State {
    fn amplify(&mut self, dry: [f64; 2], random: [f64; 2], settings: &Settings) -> [f64; 2] {
        let mut frame = self.ultrasonic.stage(0, dry);
        for (x, channel) in frame.iter_mut().zip(&mut self.channels) {
            *x = channel.valves[0].process(*x, settings.drives[0], settings.eq, |v| {
                amp::saturate(v, 1.0)
            });
        }
        // A single stage follows the second filter. The final filter feeds three.
        for (filter, stages) in [1..2, 2..4, 4..6, 6..8, 8..11].into_iter().enumerate() {
            frame = self.ultrasonic.stage(filter + 1, frame);
            for stage in stages {
                for (x, channel) in frame.iter_mut().zip(&mut self.channels) {
                    *x = channel.valves[stage].process(
                        *x,
                        settings.drives[stage],
                        settings.eq,
                        |v| v.clamp(-amp::LIMIT, amp::LIMIT).sin(),
                    );
                }
            }
        }

        std::array::from_fn(|ch| self.channels[ch].power(frame[ch], random[ch], settings))
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    ultrasonic: AmpUltrasonic,
    cabinets: amp::Cabinets<{ cabinets::BOUTIQUE.len() }>,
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

        let trim = gain / 10.0;
        let bleed = output / 16.0;
        let settings = Settings {
            drives: amp::drives(gain, 0.99, trim),
            eq: trim / rate * 22050.0,
            tone_eq: tone / rate * 22050.0,
            speaker_eq: bleed / rate * 22050.0,
            bleed,
            taps: amp::geometry(rate),
            gain,
            output,
        };

        let mix = amp::Mix {
            response: cabinets::BOUTIQUE,
            variation: [0.079; 2],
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
