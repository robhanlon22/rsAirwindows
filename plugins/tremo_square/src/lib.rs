//! TremoSquare · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,2,0b10>, metadata::METADATA);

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
    rate: f64,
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
        // Count cycles in Hertz. Keep the overshoot when the oscillator
        // wraps instead of rounding each period to the next whole frame.
        let increment = f64::powf(f64::from(control_freq), 4.0) * 882.;
        if self.rate != sample_rate && !left.is_empty() {
            if self.rate > 0. {
                self.phase *= sample_rate / self.rate;
            } else {
                self.phase = increment * (math::scale(sample_rate) - 1.);
            }
            self.rate = sample_rate;
        }
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            self.phase += increment;
            if self.phase >= sample_rate {
                self.phase -= sample_rate;
            }
            let gated =
                std::array::from_fn(|ch| self.gates[ch].process(dry[ch], self.phase / sample_rate));
            let mixed = math::mix(dry, gated, wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Gate, Kernel, Precision, State};

    #[test]
    fn gate_waits_for_a_zero_crossing_even_after_the_oscillator_switches() {
        let mut gate = Gate::default();
        assert_eq!(gate.process(-1.0, 0.1), -1.0);
        assert_eq!(gate.process(0.0, 0.2), 0.0);
        assert_eq!(gate.process(1.0, 0.9), 0.0);
        assert_eq!(gate.process(-1.0, 0.9), -1.0);
        assert_eq!(gate.process(-1.0, 0.1), -1.0);
    }

    #[test]
    fn fast_modulation_skips_switches_independently_on_each_channel() {
        // The 882 Hz oscillator changes state every 25 samples. At these
        // slower crossing intervals the original gates miss some changes
        // completely, giving each lane its own pattern of whole half-waves.
        let input = |width: usize| std::array::from_fn::<_, 310, _>(|i| [0.5, -0.5][i / width % 2]);
        let mut left = input(39);
        let mut right = input(31);
        let mut fx = State::default();
        for (l, r) in left.chunks_mut(37).zip(right.chunks_mut(37)) {
            fx.render(Precision::Double, 44100., &[1., 1.], l, r);
        }
        let check = |lane: &[f64], width: usize, expected: &[f64]| {
            for (i, &sample) in lane.iter().enumerate() {
                assert_eq!(sample, expected[i / width], "frame {i}");
            }
        };
        check(&left, 39, &[0., -0.5, 0.5, 0., 0., -0.5, 0.5, 0.]);
        check(
            &right,
            31,
            &[0., -0.5, 0., -0.5, 0.5, 0., 0.5, 0., 0.5, -0.5],
        );
    }
}
