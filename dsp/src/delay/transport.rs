//! The record head, regeneration filter and playback filter shared by
//! TapeDelay2 and PitchDelay. The effect supplies its feedback and tap motion.
use super::{behind, retreat};
use crate::{
    Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients, Feedback},
    math, noise,
    ramp::Controls,
    resample::WetClock,
};

const LENGTH: usize = 88_200;

/// The tracks advance together. The playback filters, interpolator and
/// dither must see the same sequence of samples across host buffer splits.
#[derive(Debug, Default)]
pub struct Transport {
    tracks: [Track; 2],
    playback: WetClock,
    tone: Controls<2>,
    mix: Controls<2>,
    noise: noise::Stereo,
}

impl Transport {
    pub fn reset(&mut self) {
        for track in &mut self.tracks {
            track.reset();
        }
        self.playback = WetClock::default();
        self.tone = Controls::default();
        self.mix = Controls::default();
        self.noise = noise::Stereo::default();
    }

    /// Each head receives both the integrated input and its guarded
    /// counterpart. PitchDelay needs true silence even before regeneration
    /// opens. The dry mix always sees the original host frame.
    pub fn render(
        &mut self,
        rate: f64,
        mix: f32,
        precision: Precision,
        [left, right]: [&mut [f64]; 2],
        tuning: &Tuning,
        mut heads: impl FnMut(&mut [Track; 2], [f64; 2], [f64; 2], &Tuning) -> [f64; 2],
    ) {
        let mix = math::WetDry::new(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let raw = [*l, *r].map(noise::flush_tiny);
            if let Some(input) = self.playback.input(raw, rate) {
                let guarded = self.noise.input(input[0], input[1]);
                // Retune both heads together, only on a committed tick.
                // An edit that ends between two ticks cannot move the poles.
                let setting = tuning.ramped(&mut self.tone);
                for track in &mut self.tracks {
                    track.record.retune(setting.record);
                    track.playback.retune(setting.playback);
                }
                let taps = heads(&mut self.tracks, input, guarded, &setting);
                let wet = std::array::from_fn(|i| self.tracks[i].play(taps[i], &setting));
                self.playback.push(wet);
            }
            let wet = self.playback.smooth();
            let mix = mix.ramped(&mut self.mix, rate);
            [*l, *r] = self.noise.output(mix.mix(wet, dry), precision);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    pub frequency: f64,
    q: f64,
    record: Coefficients,
    playback: Coefficients,
}

impl Tuning {
    pub fn new(freq: f32, reso: f32) -> Self {
        let frequency = f64::from(freq).powf(3.0) * 0.4 + 0.0001;
        let q = f64::from(reso).powf(2.0) + 0.01;
        Self::tune(frequency, q)
    }

    fn tune(frequency: f64, q: f64) -> Self {
        let k = (std::f64::consts::PI * frequency).tan();
        Self {
            frequency,
            q,
            record: Coefficients::from_warped::<Bandpass>(k, q),
            playback: Coefficients::from_warped::<Bandpass>(k, q * 1.618033988749895),
        }
    }

    fn ramped(&self, tone: &mut Controls<2>) -> Self {
        let [frequency, q] = tone.follow([self.frequency, self.q], WetClock::BASE);
        if frequency == self.frequency && q == self.q {
            *self
        } else {
            Self::tune(frequency, q)
        }
    }
}

#[derive(Debug, Default)]
struct HeadFilter {
    feedback: Feedback,
    history: TransposedState,
}

impl HeadFilter {
    fn retune(&mut self, coefficients: Coefficients) {
        self.feedback
            .retune(coefficients, std::slice::from_mut(&mut self.history));
    }

    fn filter(&mut self, input: f64, coefficients: Coefficients) -> f64 {
        let output = self.history.feedback_bandpass(input, coefficients);
        self.history.bound::<16>();
        output
    }
}

#[derive(Debug)]
pub struct Track {
    samples: Box<[f64]>,
    // Retreat always writes 0, LENGTH-1, LENGTH-2, ... even at variable
    // speed. A count invalidates both tracks without clearing 1.4 MB at stop.
    written: usize,
    previous: f64,
    position: f64,
    record: HeadFilter,
    playback: HeadFilter,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            samples: vec![0.0; LENGTH].into_boxed_slice(),
            written: 0,
            previous: 0.0,
            position: 0.0,
            record: Default::default(),
            playback: Default::default(),
        }
    }
}

impl Track {
    fn reset(&mut self) {
        self.written = 0;
        self.previous = 0.0;
        self.position = 0.0;
        self.record = Default::default();
        self.playback = Default::default();
    }

    /// Interpolate every skipped slot. The new head still holds the
    /// previous revolution for playback or regeneration.
    pub fn write(&mut self, input: f64, speed: f64, tuning: &Tuning) {
        let next = self.record.filter(input, tuning.record);
        let increment = (next - self.previous) / speed;
        let slots = retreat(&mut self.position, speed, LENGTH);
        self.written = (self.written + slots.len()).min(LENGTH);
        for slot in slots {
            self.samples[slot] = self.previous;
            self.previous += increment;
        }
        self.previous = next;
    }

    pub fn read(&self, distance: f64) -> f64 {
        let slot = behind(self.position, distance, LENGTH) as usize;
        if self.written != 0 && (slot == 0 || slot > LENGTH - self.written) {
            self.samples[slot]
        } else {
            0.
        }
    }

    fn play(&mut self, input: f64, tuning: &Tuning) -> f64 {
        self.playback.filter(input, tuning.playback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_hides_old_audio_through_a_full_revolution_and_fractional_crossings() {
        let mut track = Track::default();
        let tuning = Tuning::new(0.75, 0.25);
        for _ in 0..2 {
            track.samples.fill(f64::NAN);
            track.reset();
            assert_eq!(track.read(0.), 0.);
            assert_eq!(track.read(1.), 0.);
            for i in 0..200 {
                let speed = [0.1, 1.25, 3., 2_000.25][i % 4];
                track.write(0.5, speed, &tuning);
                for tap in [0., 0.25, 0.99, 1., 64.5, LENGTH as f64 - 1., track.position] {
                    let slot = behind(track.position, tap, LENGTH) as usize;
                    let stored = track.samples[slot];
                    assert_eq!(track.read(tap), if stored.is_nan() { 0. } else { stored });
                }
            }
            assert_eq!(track.written, LENGTH);
            assert!(track.samples.iter().all(|x| x.is_finite()));
        }
    }
}
