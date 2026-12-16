//! TapeDelay2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::transport::{Transport, Tuning},
};
use std::f64::consts::TAU;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    transport: Transport,
    phase: [f64; 2],
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.transport.reset();
        self.phase = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [time, regen, freq, reso, modulation, mix] = *params;
        let tuning = Tuning::new(freq, reso);
        let base = f64::from(time).powf(4.0) * 25.0 + 1.0;
        let feedback = f64::from(regen).powf(2.0);
        let flutter = f64::from(modulation).powf(5.0) * base * (tuning.frequency * 0.09 + 0.025);
        self.transport.render(
            rate,
            mix,
            precision,
            [left, right],
            &tuning,
            |tracks, input| {
                std::array::from_fn(|i| {
                    let track = &mut tracks[i];
                    let input = input[i];
                    let phase = &mut self.phase[i];
                    let speed = if flutter == 0. {
                        base
                    } else {
                        base + flutter * (phase.sin() + 1.)
                    };
                    *phase += 0.05 * input * input;
                    if *phase > TAU {
                        *phase -= TAU;
                    }
                    let sample = input + track.read(0.0) * feedback;
                    track.write(sample, speed, &tuning);
                    track.read(0.0)
                })
            },
        );
    }
}
