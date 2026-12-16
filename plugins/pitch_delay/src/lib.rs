//! PitchDelay · Airwindows (MIT)
#![forbid(unsafe_code)]
use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    delay::transport::{Track, Tuning},
    math, noise,
    resample::Smoothed,
};
use std::f64::consts::TAU;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PitchDelay",
    "rsptdl",
    &[
        Parameter::new("Time", 1.0),
        Parameter::new("Regen", 0.0),
        Parameter::new("Freq", 0.5),
        Parameter::new("Reso", 0.0),
        Parameter::new("Pitch", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use std::f64::consts::PI;

#[derive(Debug, Default)]
struct Heads {
    phase: f64,
    feedback: f64,
}
impl Heads {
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
    tracks: [Track; 2],
    heads: [Heads; 2],
    playback: Smoothed,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        for track in &mut self.tracks {
            track.reset();
        }
        self.playback = Default::default();
        self.noise = Default::default();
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
        self.playback.configure(math::scale(rate));
        let tuning = Tuning::new(freq, reso);
        let mix = math::WetDry::new(mix);
        let speed = f64::from(time).powf(4.0) * 20.0 + 1.0;
        // Regeneration samples the detector once per host block.
        let feedback: [f64; 2] = std::array::from_fn(|i| {
            f64::from(regen) * (3.0 - (self.heads[i].feedback * 2.0).abs())
        });
        let sweep = (f64::from(modulation) - 0.5) * 61.8;
        let depth = sweep.abs() * 20.0 * speed + 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.playback.advance() {
                let wet = std::array::from_fn(|i| {
                    let track = &mut self.tracks[i];
                    let heads = &mut self.heads[i];
                    track.write(dry[i] + heads.feedback * feedback[i], speed, &tuning);
                    let sample = heads.crossfade(track, sweep, depth);
                    track.play(sample, &tuning)
                });
                self.playback.push(wet);
            }
            [*l, *r] = self
                .noise
                .output(mix.mix(self.playback.frame(), dry), precision);
        }
    }
}
