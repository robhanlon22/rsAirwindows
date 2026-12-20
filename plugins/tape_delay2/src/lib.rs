//! TapeDelay2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::transport::{Transport, Tuning},
    ramp::Controls,
    resample::WetClock,
};
use std::f64::consts::TAU;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Return<State, 6, 5, true>,
    6,
    0b100000,
>;

#[derive(Debug, Default)]
struct State {
    transport: Transport,
    phase: [f64; 2],
    motion: Controls<3>,
}

fn advance_phase(phase: f64, input: f64) -> f64 {
    let next = phase + 0.05 * input * input;
    if next <= TAU {
        next
    } else if next <= 2. * TAU {
        next - TAU
    } else {
        // A large transient can cross many turns. At 2^31 input,
        // subtracting a single turn no longer changes the phase.
        next % TAU
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.transport.reset();
        self.phase = Default::default();
        self.motion = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [time, regen, freq, reso, modulation, _] = *params;
        let tuning = Tuning::new(freq, reso);
        let base = f64::from(time).powf(4.0) * 25.0 + 1.0;
        let feedback = f64::from(regen).powf(2.0);
        let flutter = f64::from(modulation).powf(5.0) * base * (tuning.frequency * 0.09 + 0.025);
        self.transport.render(
            rate,
            1.,
            precision,
            [left, right],
            &tuning,
            |tracks, _raw, input, setting| {
                let [base, flutter, feedback] = self
                    .motion
                    .follow([base, flutter, feedback], WetClock::BASE);
                std::array::from_fn(|i| {
                    let track = &mut tracks[i];
                    let input = input[i];
                    let phase = &mut self.phase[i];
                    let speed = if flutter == 0. {
                        base
                    } else {
                        base + flutter * (phase.sin() + 1.)
                    };
                    *phase = advance_phase(*phase, input);
                    let sample = input + track.read(0.0) * feedback;
                    track.write(sample, speed, setting);
                    track.read(0.0)
                })
            },
        );
    }
}

#[test]
fn flutter_phase_stays_in_range_and_keeps_the_original_single_wrap() {
    for phase in [0., TAU * 0.5, TAU] {
        for input in [0., -0.5, 1., 8., -2_147_483_648., f64::from(f32::MAX)] {
            let next = advance_phase(phase, input);
            assert!((0.0..=TAU).contains(&next));
            let old = phase + 0.05 * input * input;
            if old <= 2. * TAU {
                assert_eq!(next, if old > TAU { old - TAU } else { old });
            }
            assert_ne!(advance_phase(next, 1.), next);
        }
    }
}
