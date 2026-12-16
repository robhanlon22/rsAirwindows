//! BlockParty · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, linked::squish, math, noise};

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

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Channel {
    compressor: squish::Compressor,
    thresholds: [f64; 2],
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            compressor: Default::default(),
            thresholds: [1.0; 2],
        }
    }
}

impl Channel {
    fn process(&mut self, input: f64, target: f64, voicing: f64, scale: f64) -> f64 {
        let (drive, makeup) = squish::makeup(self.thresholds[0]);
        let mut sample = input * drive;
        let gain = self.compressor.process(scale, |bank| {
            // Unlike PurestSquish, the first limiter reshapes the signal
            // that reaches the second, and both affect the audible sample.
            let threshold = &mut self.thresholds[usize::from(bank >= 3)];
            if sample.abs() <= *threshold {
                *threshold = target;
                return (sample.abs(), None);
            }
            let edge = target * (1.0 - voicing);
            sample = sample * voicing + edge.copysign(sample);
            *threshold = sample.abs();
            let ratio = target / *threshold;
            let attack = if ratio < *threshold { target } else { ratio };
            (sample.abs(), Some(attack))
        });
        sample * gain * makeup
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[pound, wet] = params;
        let scale = math::scale(sample_rate);
        let target = squish::threshold(pound);
        let voicing = (0.6180339887498949 / scale).clamp(0.0, 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|i| self.channels[i].process(dry[i], target, voicing, scale));
            let mixed = math::mix(dry, frame, f64::from(wet));
            [*l, *r] = self
                .noise
                .output(mixed.map(|x| x.clamp(-0.999, 0.999)), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dry_mix_keeps_the_final_ceiling() {
        let mut state = State::default();
        let mut left = [1.5];
        let mut right = [-1.5];
        state.render(
            Precision::Double,
            44100.0,
            &[1.0, 0.0],
            &mut left,
            &mut right,
        );
        assert_eq!([left[0], right[0]], [0.999, -0.999]);
    }
}
