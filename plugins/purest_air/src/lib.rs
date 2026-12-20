//! PurestAir · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, slew};

// The gain detector runs on the same two physical intervals as the
// midpoint limiter. Only their correction needs rate conversion.
type Clocked = airwindows_dsp::resample::Calibrated<State, 3>;
airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<Clocked,3>,metadata::METADATA);

impl airwindows_dsp::resample::Direct<3> for State {
    fn direct(input: [f64; 2], _controls: &[f32; 3]) -> [f64; 2] {
        input
    }
}

struct Settings {
    target: f64,
    threshold: f64,
    intensity: f64,
}

#[derive(Debug, Default)]
struct Channel {
    previous: f64,
    older: f64,
    gain: f64,
}

impl Channel {
    fn track(&mut self, input: f64, settings: &Settings) {
        let current = input - self.previous;
        let earlier = self.previous - self.older;
        // The current slope weights both differences.
        let weight = current / 1.3;
        let change = current * weight - earlier * weight;
        let sense = (change * (change / 1.3)).abs() * settings.intensity;
        self.gain += settings.target - sense;
        self.gain = (self.gain * 0.5).max(-1.0);
        self.older = self.previous;
        self.previous = input;
    }

    fn process(&mut self, original: f64, input: f64, settings: &Settings) -> f64 {
        // The midpoint is its own dry reference, so its residual is zero.
        // Only the full sample can exceed the slew threshold.
        let midpoint = (input + self.previous) / 2.0;
        self.track(input, settings);
        let limited = slew::limit(input, midpoint, input - midpoint, settings.threshold);
        // PurestAir uses the host sample here, before denormal protection.
        original + (original - limited) * self.gain
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [boost, limit, wet] = params.map(f64::from);
        let amount = boost * 2.0 - 1.0;
        let settings = Settings {
            target: if amount > 0.0 { amount * 3.0 } else { amount },
            threshold: (1.0 - amount.abs()).powf(3.0),
            intensity: limit.powf(2.0) * 5.0,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let original = [*l, *r];
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| {
                self.channels[ch].process(original[ch], dry[ch], &settings)
            });
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_cut_follows_input_midpoints_instead_of_previous_outputs() {
        let mut channel = Channel {
            gain: -1.0,
            ..Default::default()
        };
        let cut = Settings {
            target: -1.0,
            threshold: 0.0,
            intensity: 0.0,
        };
        assert_eq!(channel.process(1.0, 1.0, &cut), 0.5);
        assert_eq!(channel.process(-1.0, -1.0, &cut), 0.0);
    }
}
