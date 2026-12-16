//! TremoSquare · Airwindows (MIT)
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

// Each channel latches the oscillator state at its own zero crossings.
#[derive(Debug, Default)]
struct Gate {
    positive: bool,
    muted: bool,
}

impl Gate {
    fn process(&mut self, sample: f64, phase: f64) -> f64 {
        let positive = sample >= 0.0;
        if positive != self.positive {
            self.positive = positive;
            self.muted = phase < 0.5;
        }
        if self.muted { 0.0 } else { sample }
    }
}

#[derive(Debug, Default)]
struct State {
    phase: f64,
    gates: [Gate; 2],
    noise: noise::Stereo,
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
        let &[control_freq, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let increment = f64::powf(f64::from(control_freq), 4.0) / (50.0 * overallscale);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            self.phase += increment;
            if self.phase > 1.0 {
                self.phase = 0.0;
            }
            let gated = std::array::from_fn(|ch| self.gates[ch].process(dry[ch], self.phase));
            let mixed = math::mix(dry, gated, wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Gate;

    #[test]
    fn gate_waits_for_a_zero_crossing_even_after_the_oscillator_switches() {
        let mut gate = Gate::default();
        assert_eq!(gate.process(-1.0, 0.1), -1.0);
        assert_eq!(gate.process(0.0, 0.2), 0.0);
        assert_eq!(gate.process(1.0, 0.9), 0.0);
        assert_eq!(gate.process(-1.0, 0.9), -1.0);
        assert_eq!(gate.process(-1.0, 0.1), -1.0);
    }
}
