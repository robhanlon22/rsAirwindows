//! The record head, regeneration filter and playback filter shared by
//! TapeDelay2 and PitchDelay. The effect supplies its feedback and tap motion.
use super::{behind, retreat};
use crate::{
    Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients, Feedback},
    math, noise,
    resample::Smoothed,
};

const LENGTH: usize = 88_200;

/// The tracks advance together. The playback filters, interpolator and
/// dither must see the same sequence of samples across host buffer splits.
#[derive(Debug, Default)]
pub struct Transport {
    tracks: [Track; 2],
    playback: Smoothed,
    noise: noise::Stereo,
}

impl Transport {
    pub fn reset(&mut self) {
        for track in &mut self.tracks {
            track.reset();
        }
        self.playback = Smoothed::default();
        self.noise = noise::Stereo::default();
    }

    /// Each head receives both the raw frame and the guarded dry mix.
    /// A regenerative head can record true silence without changing the mix.
    pub fn render(
        &mut self,
        rate: f64,
        mix: f32,
        precision: Precision,
        [left, right]: [&mut [f64]; 2],
        tuning: &Tuning,
        mut heads: impl FnMut(&mut [Track; 2], [f64; 2], [f64; 2]) -> [f64; 2],
    ) {
        self.playback.configure(math::scale(rate));
        // Both heads see the same settings for the whole block. A
        // change between ticks must leave the stored samples untouched.
        if self.playback.updates(left.len()).has_tick() {
            for track in &mut self.tracks {
                track.record.retune(tuning.record);
                track.playback.retune(tuning.playback);
            }
        }
        let mix = math::WetDry::new(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.playback.advance() {
                let taps = heads(&mut self.tracks, [*l, *r], dry);
                let wet = std::array::from_fn(|i| self.tracks[i].play(taps[i], tuning));
                self.playback.push(wet);
            }
            [*l, *r] = self
                .noise
                .output(mix.mix(self.playback.frame(), dry), precision);
        }
    }
}

#[derive(Debug)]
pub struct Tuning {
    pub frequency: f64,
    record: Coefficients,
    playback: Coefficients,
}

impl Tuning {
    pub fn new(freq: f32, reso: f32) -> Self {
        let frequency = f64::from(freq).powf(3.0) * 0.4 + 0.0001;
        let q = f64::from(reso).powf(2.0) + 0.01;
        Self {
            frequency,
            record: Coefficients::tune::<Bandpass>(frequency, q),
            playback: Coefficients::tune::<Bandpass>(frequency, q * 1.618033988749895),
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
    previous: f64,
    position: f64,
    record: HeadFilter,
    playback: HeadFilter,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            samples: vec![0.0; LENGTH].into_boxed_slice(),
            previous: 0.0,
            position: 0.0,
            record: Default::default(),
            playback: Default::default(),
        }
    }
}

impl Track {
    fn reset(&mut self) {
        self.samples.fill(0.0);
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
        for slot in retreat(&mut self.position, speed, LENGTH) {
            self.samples[slot] = self.previous;
            self.previous += increment;
        }
        self.previous = next;
    }

    pub fn read(&self, distance: f64) -> f64 {
        self.samples[behind(self.position, distance, LENGTH) as usize]
    }

    fn play(&mut self, input: f64, tuning: &Tuning) -> f64 {
        self.playback.filter(input, tuning.playback)
    }
}
