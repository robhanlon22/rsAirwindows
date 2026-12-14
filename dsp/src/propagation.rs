//! Shared nonlinear delay and distance stages.
const LENGTH: usize = 90;
pub(crate) struct Discontinuity {
    history: [f64; LENGTH],
    write: usize,
    position: f64,
}

impl Default for Discontinuity {
    fn default() -> Self {
        Self {
            history: [0.0; LENGTH],
            write: 1,
            position: 0.0,
        }
    }
}

impl Discontinuity {
    pub(crate) fn gain(control: f32, sample_rate: f64) -> f64 {
        let reference = f64::from(control) * 70.0 + 70.0;
        7.5e-08 * 10.0f64.powf(reference / 20.0) * crate::math::scale(sample_rate)
    }

    pub(crate) fn process(&mut self, input: f64) -> f64 {
        self.history[self.write] = input;
        self.position = self.position * 0.5 + (input * (input * 0.25 - 0.5) * 0.5).abs();
        let offset = self.position * LENGTH as f64;
        let fraction = offset - offset.floor();
        let first = (self.write + LENGTH - offset as usize) % LENGTH;
        let second = (first + LENGTH - 1) % LENGTH;
        self.write = (self.write + 1) % LENGTH;
        self.history[first] * (1.0 - fraction) + self.history[second] * fraction
    }
}

#[derive(Default, Debug)]
pub(crate) struct FastDistance {
    position: [f32; 4],
    velocity: [f32; 4],
}

impl FastDistance {
    pub(crate) fn process(&mut self, input: f64, distance: f32, single: bool) -> f64 {
        let rate = distance * 0.875;
        let first = self.position[0];
        let old = self.velocity[0];
        self.velocity[0] = if single {
            rate * (input as f32 * 0.5 - first - old) + old
        } else {
            (f64::from(rate) * (input * 0.5 - f64::from(first) - f64::from(old)) + f64::from(old))
                as f32
        };
        for (pair, v) in self.position.windows(2).zip(&mut self.velocity[1..]) {
            *v += distance * (pair[0] - pair[1] - *v);
        }
        self.position[0] += rate * self.velocity[0];
        for (p, v) in self.position[1..].iter_mut().zip(&self.velocity[1..]) {
            *p += distance * v;
        }
        f64::from(self.position[2] + self.position[3])
    }
}

/// A three-point fractional tap with the original curvature correction.
/// ADT scales the result by the voice level. Vibrato halves it.
pub(crate) fn tap(history: &[f64], write: usize, delay: f64) -> f64 {
    let start = write + delay.floor() as usize;
    let fraction = delay - delay.floor();
    let a = history[start];
    let b = history[start + 1];
    let c = history[start + 2];
    a * (1.0 - fraction) + b + c * fraction - (a - b - (b - c)) / 50.0
}

#[derive(Default, Debug)]
pub(crate) struct Air {
    previous: f64,
    odd: f64,
    even: f64,
}

impl Air {
    pub(crate) fn process(&mut self, input: f64, flip: bool) -> f64 {
        let change = self.previous - input;
        let correction = if flip {
            self.even += change;
            self.odd -= change;
            self.even
        } else {
            self.odd += change;
            self.even -= change;
            self.odd
        };
        self.odd = (self.odd - (self.odd - self.even) / 256.0) / 1.0001;
        self.even = (self.even - (self.even - self.odd) / 256.0) / 1.0001;
        self.previous = input;
        input + correction
    }
}
