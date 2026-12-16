//! TapeDelay2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    delay::transport::{Transport, Tuning},
};
use std::f64::consts::TAU;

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
