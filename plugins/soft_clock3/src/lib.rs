//! SoftClock3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clock, math};
use metadata::triplet;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    clock: clock::Clock,
    bpm: f64,
    step: f64,
    swing_depth: f64,
}

impl State {
    fn swagger(&mut self, bpm: f64, accent: f64) -> f64 {
        if self.bpm != bpm {
            self.bpm = bpm;
            self.step = tempo_step(bpm);
            self.swing_depth =
                ((0.5 - (self.step - 0.5).abs()) * 2.0).powf(1.618033988749894) * 0.5;
        }
        // Flavor can be automated independently of tempo.
        self.swing_depth * accent
    }
}

fn tempo_step(bpm: f64) -> f64 {
    use std::f64::consts::PI;
    // Invert the tempo curve by Newton's method. Starting above the
    // root, six iterations resolve the original grid for 40..=240 BPM.
    let mut estimate: f64 = 20.0;
    for _ in 0..6 {
        let power = 0.016666666666 * estimate.powf(PI);
        let error = power + estimate * PI + 20.0 - bpm;
        estimate -= error / (PI * (1.0 + power / estimate));
    }

    // Reproduce the original rounding on its hundredth and thousandth steps.
    let thousandths = (estimate * 1000.0) as i32;
    let mut step = f64::from(thousandths / 1000);
    for _ in 0..=(thousandths % 1000) / 10 {
        step += 0.01;
    }
    for _ in (thousandths % 10)..10 {
        step -= 0.001;
    }
    (0.5 - (step.fract() - 0.5).abs()) * 2.0 * 0.75
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[tempo, count, tuple, triplets, flavor] = params;
        let t = clock::Timing::new(sample_rate, tempo, count, tuple);
        let accent = f64::from(flavor);
        let swagger = self.swagger(t.bpm, accent);
        self.clock.pattern(
            &t,
            clock::Pattern {
                first: 0.9,
                first_offset: 0.0,
                accent_offset: 0.0,
                swing: (triplet(f64::from(triplets)) + swagger) * t.samples * 0.33333,
                swagger,
            },
        );
        let chase = (self.step * 0.000125 + 1.25e-05) / math::scale(sample_rate);
        let pulse = clock::Pulse {
            accent,
            chase,
            decay: 0.9999 - chase * (2.0 * self.step + 2.0),
            width: (0.085 + accent * 0.04 - (1.0 - self.step) * 0.06) / chase,
        };
        self.clock.render_triplet(&t, pulse, precision, left, right);
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, State, tempo_step};

    #[test]
    fn every_tempo_preserves_the_original_rounding() {
        fn original_step(bpm: f64) -> f64 {
            use std::f64::consts::PI;
            let tempo = |step: f64| 0.016666666666 * step.powf(PI) + step * PI + 20.0;
            let mut step = 20.0;
            let mut trial = 250.0;
            while trial > bpm {
                step -= 1.0;
                trial = tempo(step);
            }
            while trial < bpm {
                step += 0.01;
                trial = tempo(step);
            }
            while trial > bpm {
                step -= 0.001;
                trial = tempo(step);
            }
            (0.5 - (step.fract() - 0.5).abs()) * 2.0 * 0.75
        }

        for bpm in 40..=240 {
            let bpm = f64::from(bpm);
            assert_eq!(tempo_step(bpm), original_step(bpm), "{bpm} BPM");
        }
    }

    #[test]
    fn flavor_updates_swing_at_constant_tempo() {
        // One silent sample before the first swung beat gives both instances
        // identical phase. Changing only Flavor must match setting it initially.
        for precision in [
            airwindows_dsp::Precision::Single,
            airwindows_dsp::Precision::Double,
        ] {
            let render = |initial: f32| {
                let mut state = State::default();
                let mut params = [0.4, 0.125, 1.0, 1.0, initial];
                state.render(precision, 44100.0, &params, &mut [0.0], &mut [0.0]);
                params[4] = 1.0;
                let mut left = vec![0.0; 16000];
                let mut right = left.clone();
                state.render(precision, 44100.0, &params, &mut left, &mut right);
                left
            };
            let expected = render(1.0);
            assert!(expected.iter().any(|x| x.abs() > 0.001));
            assert!(render(0.0) == expected);
        }
    }
}
