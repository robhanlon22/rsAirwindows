//! VariMu · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, linked::pressure::Envelope, math, noise};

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
    threshold: f64,
    makeup: f64,
    release: f64,
    fastest: f64,
    output: f64,
    wet: f64,
}

impl Settings {
    fn new(rate: f64, params: &[f32]) -> Self {
        let threshold = 1.001 - (1.0 - (1.0 - f64::from(params[0])).powf(3.0));
        let gain = (1.0 / threshold).sqrt();
        let makeup = ((gain + gain.sqrt()) / 2.0).sqrt();
        let release = (1.15 - f64::from(params[1])).powf(5.0) * 32768.0 / (2.0 * math::scale(rate));
        Self {
            threshold,
            makeup,
            release,
            fastest: release.sqrt(),
            output: (makeup.sqrt() * f64::from(params[2])).min(1.0),
            wet: f64::from(params[3]),
        }
    }
}

struct Channel {
    // Two interleaved gain envelopes share a single peak detector.
    envelopes: [Envelope; 2],
    previous: f64,
    noise: i32,
    seed: u32,
}

impl Channel {
    fn new(noise: i32, seed: u32) -> Self {
        Self {
            envelopes: [Envelope::default(); 2],
            previous: 0.0,
            noise,
            seed,
        }
    }

    fn process(
        &mut self,
        input: f64,
        lane: usize,
        settings: &Settings,
        precision: Precision,
    ) -> f64 {
        let dry = noise::residue(input, &mut self.noise);
        let level = dry.abs().min(self.previous.abs());
        self.previous = dry;
        let gain = self.envelopes[lane].track(
            level * level,
            settings.threshold,
            settings.release,
            settings.fastest,
        );
        let gain = (gain + gain.powf(2.0)) / 2.0;
        let wet = dry * settings.makeup * gain * settings.output;
        let mut output = dry * (1.0 - settings.wet) + wet * settings.wet;
        noise::xorshift(&mut self.seed);
        if precision.is_single() {
            noise::dither(&mut output, self.seed, 5.5e-36);
        }
        output
    }
}

struct State {
    left: Channel,
    right: Channel,
    lane: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            left: Channel::new(0, 123456789),
            right: Channel::new(850010, 987654321),
            lane: 0,
        }
    }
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
        let settings = Settings::new(rate, params);
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.process(*l, self.lane, &settings, precision);
            *r = self.right.process(*r, self.lane, &settings, precision);
            self.lane ^= 1;
        }
    }
}
