//! PitchDelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    delay::transport::{Track, Transport, Tuning},
};
use std::f64::consts::{PI, TAU};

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
struct Heads {
    phase: f64,
    feedback: f64,
}

impl Heads {
    // Recalculate gain from the last crossfade on every delay tick.
    fn regeneration(&self, regen: f64) -> f64 {
        let gain = regen * (3.0 - (self.feedback * 2.0).abs());
        self.feedback * gain
    }

    fn crossfade(&mut self, track: &Track, speed: f64, depth: f64) -> f64 {
        self.phase += 0.0001 * speed;
        if self.phase < 0.0 {
            self.phase += TAU;
        }
        if self.phase > TAU {
            self.phase -= TAU;
        }
        let mut other = self.phase + PI;
        if other > TAU {
            other -= TAU;
        }
        let tap = |phase: f64| {
            let gain = ((phase + PI * 1.5).sin() + 1.0) * 0.25;
            track.read(phase * depth) * gain
        };
        let sample = tap(self.phase) + tap(other);
        self.feedback = sample.sin();
        sample
    }
}

#[derive(Debug, Default)]
struct State {
    transport: Transport,
    heads: [Heads; 2],
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.transport.reset();
        self.heads = Default::default();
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
        let speed = f64::from(time).powf(4.0) * 20.0 + 1.0;
        let regen = f64::from(regen);
        let sweep = (f64::from(modulation) - 0.5) * 61.8;
        let depth = sweep.abs() * 20.0 * speed + 1.0;
        self.transport.render(
            rate,
            mix,
            precision,
            [left, right],
            &tuning,
            |i, track, input| {
                let heads = &mut self.heads[i];
                track.write(input + heads.regeneration(regen), speed, &tuning);
                heads.crossfade(track, sweep, depth)
            },
        );
    }
}
