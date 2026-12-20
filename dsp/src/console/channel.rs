//! Channel strip models in menu order. Later versions add two desks,
//! a signal-dependent high-pass and a three-sample slew detector.
mod drive_match;
pub use drive_match::{DriveMatch, lowpass_pair};

use super::curve;
use crate::delay::FractionalTap;

#[derive(Debug)]
pub struct Model {
    pub bass: f64,
    pub slew: f64,
    pub cutoff: f64,
    taps: [FractionalTap; 3],
}

impl Model {
    pub fn new(index: usize, scale: f64) -> Self {
        let (bass, slew, cutoff) = match index {
            1 => (0.004096, 0.59969536, 27216.0), // API
            2 => (0.004913, 0.84934656, 23011.0), // SSL
            3 => (0.009216, 0.149, 18544.0),      // Teac
            4 => (0.011449, 0.092, 19748.0),      // Mackie
            _ => (0.005832, 0.33362176, 28811.0), // Neve
        };
        Self {
            bass,
            // Feedback reads precede this frame's write. Tap zero is the
            // preceding host frame, one sample closer than the physical lag.
            taps: std::array::from_fn(|i| FractionalTap::new((i + 1) as f64 * scale - 1.)),
            slew,
            cutoff,
        }
    }
}

pub fn limit(sample: f64, previous: f64, threshold: f64) -> f64 {
    constrain(sample, previous, sample - previous, threshold)
}

fn constrain(sample: f64, previous: f64, delta: f64, limit: f64) -> f64 {
    if delta > limit {
        previous + limit
    } else if delta < -limit {
        previous - limit
    } else {
        sample
    }
}

/// Histories for the two interleaved high-pass lanes and the three-tap
/// slew detector. At the design rate these read exactly the original
/// odd/even memories and 1, 2, 3 sample delays.
#[derive(Debug, Default)]
struct Feedback {
    previous: [f64; 16],
    newest: usize,
}
impl Feedback {
    #[inline]
    fn read(&self, tap: &FractionalTap) -> f64 {
        tap.read(|i| self.previous[(self.newest + i) & 15])
    }
    #[inline]
    fn push(&mut self, value: f64) {
        self.newest = self.newest.wrapping_sub(1) & 15;
        self.previous[self.newest] = value;
    }
}

#[derive(Debug, Default)]
pub struct Bass(Feedback);
impl Bass {
    #[inline]
    pub fn process(&mut self, model: &Model, process: impl FnOnce(&mut f64) -> f64) -> f64 {
        self.process_at(model.taps[1], process)
    }
    /// Delay of the preceding update on an alternating lane, measured
    /// from the most recent completed host frame.
    #[inline]
    pub fn process_at(&mut self, tap: FractionalTap, process: impl FnOnce(&mut f64) -> f64) -> f64 {
        let mut state = self.0.read(&tap);
        let output = process(&mut state);
        self.0.push(state);
        output
    }

    /// Retain the original cutoff and the two-design-tick separation
    /// of the alternating filter banks while accepting native audio.
    #[inline]
    pub fn lowpass_at(&mut self, tap: FractionalTap, input: f64, amount: f64) -> f64 {
        self.process_at(tap, |state| {
            *state = crate::math::one_pole(*state, input, amount);
            *state
        })
    }

    pub fn silent(&self) -> bool {
        self.0.previous.iter().all(|&v| v == 0.)
    }
}

#[derive(Debug, Default)]
pub struct Slew(Feedback);
impl Slew {
    pub fn limit(&mut self, x: f64, model: &Model) -> f64 {
        let [a, b, c] = model.taps.map(|tap| self.0.read(&tap));
        let delta = (b - c) * 0.381966011250105 - (a - b) * 0.6180339887498949 + (x - a);
        let y = constrain(x, a, delta, model.slew);
        self.0.push(x * 0.381966011250105 + y * 0.6180339887498949);
        y
    }
}

pub fn highpass(sample: f64, bass: &mut f64, amount: f64) -> f64 {
    *bass = crate::math::one_pole(*bass, sample, amount);
    sample - *bass
}

pub fn rectifier(x: f64, density: f64) -> f64 {
    let phase = x.abs() * crate::clip::SINE_LIMIT;
    let shaped = if phase > crate::clip::SINE_LIMIT {
        1.0
    } else {
        phase.sin()
    };
    let dry = x * (1.0 - density);
    if x > 0.0 {
        dry + shaped * density
    } else {
        dry - shaped * density
    }
}

pub fn spiral(x: f64) -> f64 {
    curve::spiral(x.clamp(-1.0, 1.0) * 1.2533141373155)
}

#[derive(Debug)]
pub struct Drive {
    density: f64,
    thickness: f64,
}

impl Drive {
    pub fn new(control: f32) -> Self {
        let amount = f64::from(control) * 2.0;
        Self {
            density: amount.min(1.0),
            thickness: (amount - 1.0).max(0.0),
        }
    }

    pub fn track_bass(&self, x: f64, bass: &mut f64, amount: f64) -> f64 {
        let nonlinearity = 5.0 - self.density;
        let scale = (2.0 - (x + nonlinearity) / nonlinearity).abs();
        let feedback = 1.0 - amount * scale;
        // Extreme overload can push this pole below -1. Clear just the
        // affected bank before the runaway bias reaches ChannelX's polynomial.
        *bass = if feedback <= -1.0 {
            0.0
        } else {
            *bass * feedback + x * amount * scale
        };
        *bass
    }

    pub fn saturate(&self, sample: f64) -> f64 {
        self.blend(
            sample,
            spiral(sample),
            (sample.clamp(-1.0, 1.0) * crate::clip::SINE_LIMIT).sin(),
        )
    }

    pub fn blend(&self, dry: f64, distorted: f64, thick: f64) -> f64 {
        if self.density < 1.0 {
            dry * (1.0 - self.density) + distorted * self.density
        } else if self.thickness > 0.0 {
            distorted * (1.0 - self.thickness) + thick * self.thickness
        } else {
            distorted
        }
    }
}

#[derive(Debug, Default)]
pub struct Atmosphere(crate::delay::TapHistory<13, 1, 64>);
impl Atmosphere {
    pub fn prepare(&mut self, rate: f64) {
        self.0.prepare(crate::math::scale(rate));
    }

    pub fn thresholds(rate: f64) -> [f64; 13] {
        let scale = crate::math::scale(rate);
        [
            0.618033988749894,
            0.679837387624884,
            0.747821126387373,
            0.82260323902611,
            0.904863562928721,
            0.995349919221593,
            1.094884911143752,
            1.204373402258128,
            1.32481074248394,
            1.457291816732335,
            1.603020998405568,
            1.763323098246125,
            1.939655408070737,
        ]
        .map(|x| x / scale)
    }

    pub fn constrain(&mut self, dry: f64, mut shaped: f64, thresholds: &[f64; 13]) -> f64 {
        self.0.push([dry]);
        for ([previous], &threshold) in self.0.frames().zip(thresholds) {
            shaped = limit(shaped, previous, threshold);
        }
        shaped
    }
}
