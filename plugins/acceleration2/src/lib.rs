//! Acceleration2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    biquad::TransposedState,
    filters::{Coefficients, Lowpass},
    math, noise,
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

#[derive(Debug)]
struct Channel {
    history: [f64; 34],
    smoothing: TransposedState,
    output: TransposedState,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            history: [0.0; 34],
            smoothing: Default::default(),
            output: Default::default(),
        }
    }
}

struct Settings {
    spacing: usize,
    intensity: f64,
    smoothing: Coefficients,
    output: Coefficients,
}

impl Channel {
    fn acceleration(&mut self, input: f64, spacing: usize) -> f64 {
        // Shift only as far as the current detector reads, plus the extra
        // sample retained by the original when spacing increases.
        let end = spacing * 2;
        self.history.copy_within(..=end, 1);
        self.history[0] = input;
        let recent = input - self.history[spacing];
        let earlier = self.history[spacing] - self.history[end];
        (recent * recent.abs() - earlier * earlier.abs()).abs()
    }

    fn process(&mut self, input: f64, settings: &Settings) -> f64 {
        let smooth = self.smoothing.filter(input, settings.smoothing);
        // Rapid Limit changes can reinforce the integrators on every retune.
        self.smoothing.bound::<64>();
        let amount = (settings.intensity * self.acceleration(input, settings.spacing)).min(1.0);
        let mixed = input * (1.0 - amount) + smooth * amount;
        self.output.filter(mixed, settings.output)
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [limit, wet] = params.map(f64::from);
        let intensity = limit.powf(3.0) * 32.0;
        #[expect(
            clippy::approx_constant,
            reason = "The original low-pass response uses a rounded resonance"
        )]
        let lowpass = |frequency| Coefficients::tune::<Lowpass>(frequency / rate, 0.7071);
        let settings = Settings {
            spacing: ((1.73 * math::scale(rate)) as usize + 1).min(16),
            intensity: intensity * intensity,
            smoothing: lowpass(20000.0 * (1.0 - limit * 0.6180339887498949)),
            output: lowpass(20000.0),
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| self.channels[ch].process(dry[ch], &settings));
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_limit_automation_keeps_the_smoothing_filter_finite() {
        let mut state = State::default();
        for cycle in 0..1024 {
            let mut l = [0.5, -0.5, 0.5, -0.5];
            let mut r = [-0.375, 0.375, -0.375, 0.375];
            state.render(
                Precision::Double,
                44100.0,
                &[1.0, 1.0],
                &mut l[..1],
                &mut r[..1],
            );
            state.render(
                Precision::Double,
                44100.0,
                &[0.0, 1.0],
                &mut l[1..],
                &mut r[1..],
            );
            assert!(
                l.into_iter().chain(r).all(f64::is_finite),
                "failed on cycle {cycle}"
            );
        }
    }
}
