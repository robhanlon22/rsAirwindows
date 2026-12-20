//! PitchDelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::transport::{Track, Transport, Tuning},
    noise,
    ramp::{Controls, Crossfade},
    resample::WetClock,
};
use std::f64::consts::{PI, TAU};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 6, airwindows_dsp::resample::Linear<5, true>>;

#[derive(Debug, Default)]
struct Heads {
    phase: f64,
    last: [f64; 2],
}

#[derive(Clone, Copy)]
struct Tap {
    distance: f64,
    gain: f64,
}

impl Tap {
    fn read(&self, track: &Track) -> f64 {
        track.read(self.distance) * self.gain
    }
}

impl Heads {
    // Recalculate gain from the last crossfade on every delay tick.
    fn regeneration(&self, i: usize, regen: f64) -> f64 {
        if regen == 0. {
            return 0.;
        }
        let previous = self.last[i].sin();
        let gain = regen * (3. - (previous * 2.).abs());
        previous * gain
    }

    // Both channels use the same two heads and crossfade.
    fn advance(&mut self, speed: f64) {
        self.phase += 0.0001 * speed;
        if self.phase < 0.0 {
            self.phase += TAU;
        }
        if self.phase > TAU {
            self.phase -= TAU;
        }
    }

    fn taps(&self, depth: f64) -> [Tap; 2] {
        let mut other = self.phase + PI;
        if other > TAU {
            other -= TAU;
        }
        [self.phase, other].map(|phase| Tap {
            distance: phase * depth,
            gain: ((phase + PI * 1.5).sin() + 1.) * 0.25,
        })
    }
}

#[derive(Debug, Default)]
struct State {
    transport: Transport,
    heads: Heads,
    depth: Crossfade<f64>,
    motion: Controls<3>,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.transport.reset();
        self.heads = Default::default();
        self.depth = Default::default();
        self.motion = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [time, regen, freq, reso, modulation, _] = *params;
        let tuning = Tuning::new(freq, reso);
        let speed = f64::from(time).powf(4.0) * 20.0 + 1.0;
        let regen = f64::from(regen);
        let sweep = (f64::from(modulation) - 0.5) * 61.8;
        let depth = sweep.abs() * 20.0 * speed + 1.0;
        self.transport.render(
            precision,
            [left, right],
            &tuning,
            |tracks, raw, _dry, setting| {
                // Regen can exceed unity. Even with Regen down, recording
                // the dry guard would seed a tone when it comes back up.
                let input = raw.map(noise::flush_tiny);
                let [speed, sweep, regen] =
                    self.motion.follow([speed, sweep, regen], WetClock::BASE);
                self.heads.advance(sweep);
                // A Pitch or Time edit moves both heads by up to a full
                // turn of the modulation. Read and fade the two spans
                // at the same oscillator phase before feeding back.
                let (from, to, blend) = self.depth.advance(depth, WetClock::BASE);
                let [a, b] = self.heads.taps(from);
                let next = (from != to).then(|| self.heads.taps(to));
                std::array::from_fn(|i| {
                    let track = &mut tracks[i];
                    track.write(input[i] + self.heads.regeneration(i, regen), speed, setting);
                    let old = a.read(track) + b.read(track);
                    let sample = if let Some([c, d]) = next {
                        old * (1. - blend) + (c.read(track) + d.read(track)) * blend
                    } else {
                        old
                    };
                    self.heads.last[i] = sample;
                    sample
                })
            },
        );
    }
}

#[test]
fn the_recording_stays_silent_before_and_after_regen_opens() {
    let mut state = State::default();
    for block in 0..64 {
        let regen = if block < 8 { 0. } else { 1. };
        let mut l = [0.; 1024];
        let mut r = l;
        state.render(
            Precision::Double,
            44_100.,
            &[1., regen, 0.5, 0., 0.5, 1.],
            &mut l,
            &mut r,
        );
        assert_eq!(state.heads.last, [0.; 2]);
        assert!(l.iter().chain(&r).all(|&s| s == 0.));
    }
}
