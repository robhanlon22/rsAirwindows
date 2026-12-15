//! The record head, regeneration filter and playback filter shared by
//! TapeDelay2 and PitchDelay. The effect supplies its feedback and tap motion.
use super::{behind, retreat};
use crate::{
    biquad::TransposedState,
    filters::{Bandpass, Coefficients},
    resample::Interpolator,
};

const LENGTH: usize = 88200;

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

#[derive(Debug)]
pub struct Track {
    samples: Box<[f64]>,
    previous: f64,
    position: f64,
    record: TransposedState,
    playback: TransposedState,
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
    pub fn reset(&mut self) {
        self.samples.fill(0.0);
        self.previous = 0.0;
        self.position = 0.0;
        self.record = Default::default();
        self.playback = Default::default();
    }

    /// Interpolate every skipped slot. The new head still holds the
    /// previous revolution for playback or regeneration.
    pub fn write(&mut self, input: f64, speed: f64, tuning: &Tuning) {
        let next = self.record.bandpass(input, tuning.record);
        self.record.bound::<16>();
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

    pub fn play(&mut self, input: f64, tuning: &Tuning) -> f64 {
        let output = self.playback.bandpass(input, tuning.playback);
        self.playback.bound::<16>();
        output
    }
}

#[derive(Debug, Default)]
pub struct Playback {
    clock: Interpolator,
    smooth: [[f64; 3]; 2],
}

impl Playback {
    pub fn configure(&mut self, scale: f64) {
        self.clock.configure(scale);
    }
    pub fn advance(&mut self) -> bool {
        self.clock.advance()
    }
    pub fn push(&mut self, frame: [f64; 2]) {
        self.clock.push(frame);
    }
    pub fn frame(&mut self) -> [f64; 2] {
        let frame = self.clock.frame();
        std::array::from_fn(|ch| self.clock.smooth(frame[ch], &mut self.smooth[ch]))
    }
}
