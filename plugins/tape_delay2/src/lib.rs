//! TapeDelay2 · Airwindows (MIT)
#![forbid(unsafe_code)]
use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    delay::transport::{Transport, Tuning},
};
use std::f64::consts::TAU;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeDelay2",
    "rstpdm",
    &[
        Parameter::new("Time", 1.0),
        Parameter::new("Regen", 0.0),
        Parameter::new("Freq", 0.5),
        Parameter::new("Reso", 0.0),
        Parameter::new("Flutter", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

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
            |i, track, input| {
                let phase = &mut self.phase[i];
                let speed = base + flutter * (phase.sin() + 1.0);
                *phase += 0.05 * input * input;
                if *phase > TAU {
                    *phase -= TAU;
                }
                let sample = input + track.read(0.0) * feedback;
                track.write(sample, speed, &tuning);
                track.read(0.0)
            },
        );
    }
}
