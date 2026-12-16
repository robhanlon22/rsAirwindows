//! Distance2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::channel::Atmosphere, math, noise};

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

#[derive(Debug)]
struct Settings {
    thresholds: [f64; 13],
    slew: f64,
    offset: f64,
    level: f64,
    second: f64,
    third: f64,
    wet: f64,
}

#[derive(Debug, Default)]
struct Smoother {
    previous: f64,
    older: f64,
}

impl Smoother {
    fn process(&mut self, dry: f64, s: &Settings, constrain: impl FnOnce(f64) -> f64) -> f64 {
        let offset = s.offset - (self.previous - dry);
        let driven = (dry + offset * s.offset) * s.wet * s.slew;
        let limited = constrain(driven);
        let corrected = limited * s.level / s.slew - offset * s.offset;
        let third = (corrected + self.older * s.third) / (s.third + 1.0);
        let second = noise::flush_tiny((third + self.previous * s.second) / (s.second + 1.0));
        self.older = self.previous;
        self.previous = second;
        second * s.level
    }
}

#[derive(Debug, Default)]
struct Channel {
    atmosphere: Atmosphere,
    smoother: Smoother,
}

impl Channel {
    fn process(&mut self, dry: f64, s: &Settings) -> f64 {
        self.smoother.process(dry, s, |driven| {
            self.atmosphere.constrain(dry, driven, &s.thresholds)
        })
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    bias: Smoother,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [atmosphere, darken, wet] = params.map(f64::from);
        let slew = (atmosphere.powf(3.0) * 24.0 + 0.6) * math::scale(rate);
        let filter = slew * darken;
        let settings = Settings {
            thresholds: Atmosphere::thresholds(rate),
            slew,
            offset: atmosphere * 0.1618,
            level: 1.0 + filter / 12.0 * atmosphere,
            second: filter / 3.0,
            third: filter / 5.0,
            wet,
        };
        // The asymmetric drive produces a control-dependent DC component.
        // Track its zero-input response through the same smoothing, even
        // during automation. With zero history only the tightest limit binds.
        let limit = settings.thresholds[0];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r].map(noise::flush_tiny);
            let bias = self
                .bias
                .process(0.0, &settings, |x| x.clamp(-limit, limit));
            let frame =
                std::array::from_fn(|ch| self.channels[ch].process(dry[ch], &settings) - bias);
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}
