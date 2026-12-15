//! SoftClock3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clock, math};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SoftClock3",
    "rssfc3",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo).unit("bpm"),
        Parameter::new("Count", 0.2).menu(clock::COUNTS),
        Parameter::new("Tuple", 0.2)
            .curve(clock::subdivision)
            .unit("th note"),
        Parameter::new("Triplet", 0.0).curve(triplet),
        Parameter::new("Flavor", 0.5),
    ],
);

// The original processor switches at half a scaled unit. Apply the
// threshold at control precision for both playback and the host readout.
fn triplet(x: f64) -> f64 {
    if f64::from(x as f32) * 1.99 > 0.5 {
        1.0
    } else {
        0.0
    }
}

#[derive(Default)]
struct State {
    clock: clock::Clock,
    bpm: f64,
    step: f64,
}
impl State {
    fn swagger(&mut self, bpm: f64, accent: f64) -> f64 {
        if self.bpm != bpm {
            self.bpm = bpm;
            self.step = tempo_step(bpm);
        }
        // Flavor can be automated independently of tempo.
        ((0.5 - (self.step - 0.5).abs()) * 2.0).powf(1.618033988749894) * 0.5 * accent
    }
}
fn tempo_step(bpm: f64) -> f64 {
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
    use super::{Kernel, State};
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
