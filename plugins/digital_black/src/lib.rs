//! DigitalBlack · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    gates: [Gate; 2],
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Gate {
    negative_frames: f64,
    hold: f64,
}

impl Gate {
    fn process(&mut self, sample: f64, threshold: f64, release: f64, step: f64) -> f64 {
        // The last negative half-cycle sets the release time. A positive
        // attack can open the gate before we have measured one.
        self.negative_frames = if sample > 0.0 {
            0.
        } else {
            (self.negative_frames + step).min(6000.)
        };
        self.hold = if sample.abs() > threshold {
            self.hold.max(self.negative_frames.max(1.))
        } else {
            (self.hold - release).max(0.0)
        };
        if self.hold >= 1.0 {
            return sample;
        }
        if self.hold == 0.0 {
            // Here |sample| <= threshold <= 0.334. The old closed-gate
            // cutoff always silenced 3*(1-cos(sample)) <= 1.5*threshold².
            return 0.0;
        }
        // As the gate closes, fade into the original nonlinear response.
        let shaped = (1.0 - sample.abs().cos()).copysign(sample);
        sample * self.hold + shaped * (1.0 - self.hold)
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
        let [control, wet] = params.map(f64::from);
        let threshold = control.powf(4.0) / 3.0 + 0.00018;
        let step = 1. / math::scale(sample_rate);
        let release = 0.0064 * step;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let gated =
                std::array::from_fn(|ch| self.gates[ch].process(dry[ch], threshold, release, step));
            [*l, *r] = self.noise.output(math::mix(dry, gated, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Gate;

    #[test]
    fn a_positive_retrigger_opens_the_gate_without_shortening_a_longer_hold() {
        let mut gate = Gate::default();
        let mut run = |sample| gate.process(sample, 0.1, 0.5, 1.);
        assert_eq!(run(0.2), 0.2);
        let tail = run(0.05);
        assert!(tail > 0. && tail < 0.05);
        assert_eq!(run(0.2), 0.2);
        for _ in 0..3 {
            assert_eq!(run(-0.2), -0.2);
        }
        assert_eq!(run(0.2), 0.2);
        for _ in 0..4 {
            assert_eq!(run(0.05), 0.05);
        }
        assert_eq!(run(0.05), tail);
        assert_eq!(run(0.05), 0.0);
    }
}
