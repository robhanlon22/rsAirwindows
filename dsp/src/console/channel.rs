//! Channel strip models in menu order. Later versions add two desks,
//! a signal-dependent high-pass and a three-sample slew detector.
use super::curve;

pub(crate) struct Model {
    pub(crate) bass: f64,
    pub(crate) slew: f64,
    pub(crate) cutoff: f64,
}

impl Model {
    pub(crate) fn new(index: usize, scale: f64) -> Self {
        let (bass, slew, cutoff) = match index {
            1 => (0.004096, 0.59969536, 27216.0), // API
            2 => (0.004913, 0.84934656, 23011.0), // SSL
            3 => (0.009216, 0.149, 18544.0),      // Teac
            4 => (0.011449, 0.092, 19748.0),      // Mackie
            _ => (0.005832, 0.33362176, 28811.0), // Neve
        };
        Self {
            bass: bass / scale,
            slew,
            cutoff,
        }
    }
}

pub(crate) fn limit(sample: f64, previous: f64, threshold: f64) -> f64 {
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

#[derive(Default)]
pub(crate) struct Slew([f64; 3]);
impl Slew {
    pub(crate) fn limit(&mut self, x: f64, threshold: f64) -> f64 {
        let [a, b, c] = self.0;
        let delta = (b - c) * 0.381966011250105 - (a - b) * 0.6180339887498949 + (x - a);
        let y = constrain(x, a, delta, threshold);
        self.0 = [x * 0.381966011250105 + y * 0.6180339887498949, a, b];
        y
    }
}

pub(crate) fn highpass(sample: f64, bass: &mut f64, amount: f64) -> f64 {
    *bass = *bass * (1.0 - amount) + sample * amount;
    sample - *bass
}

pub(crate) fn rectifier(x: f64, density: f64) -> f64 {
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

pub(crate) fn spiral(x: f64) -> f64 {
    curve::spiral(x.clamp(-1.0, 1.0) * 1.2533141373155)
}

pub(crate) struct Drive {
    density: f64,
    thickness: f64,
}

impl Drive {
    pub(crate) fn new(control: f32) -> Self {
        let amount = f64::from(control) * 2.0;
        Self {
            density: amount.min(1.0),
            thickness: (amount - 1.0).max(0.0),
        }
    }

    pub(crate) fn track_bass(&self, x: f64, bass: &mut f64, amount: f64) -> f64 {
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

    pub(crate) fn saturate(&self, sample: f64) -> f64 {
        self.blend(
            sample,
            spiral(sample),
            (sample.clamp(-1.0, 1.0) * crate::clip::SINE_LIMIT).sin(),
        )
    }

    pub(crate) fn blend(&self, dry: f64, distorted: f64, thick: f64) -> f64 {
        if self.density < 1.0 {
            dry * (1.0 - self.density) + distorted * self.density
        } else if self.thickness > 0.0 {
            distorted * (1.0 - self.thickness) + thick * self.thickness
        } else {
            distorted
        }
    }
}

#[derive(Default)]
pub(crate) struct Atmosphere([f64; 13]);
impl Atmosphere {
    pub(crate) fn thresholds(rate: f64) -> [f64; 13] {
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

    pub(crate) fn constrain(&mut self, dry: f64, mut shaped: f64, thresholds: &[f64; 13]) -> f64 {
        for (&previous, &threshold) in self.0.iter().zip(thresholds) {
            shaped = limit(shaped, previous, threshold);
        }
        // Store the pre-curve signal even when the current frame was limited.
        self.0.rotate_right(1);
        self.0[0] = dry;
        shaped
    }
}
