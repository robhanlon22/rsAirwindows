//! Airwindows' predictor used by Kalman and both edges of Wolfbot.
#[derive(Debug, Default)]
pub struct Predictor {
    samples: [f64; 3],
    slopes: [f64; 3],
    accelerations: [f64; 3],
    estimate: f64,
    gain: f64,
}

impl Predictor {
    fn predict(&mut self, input: f64) -> f64 {
        let [a, b, c] = self.samples;
        let [first, second, third] = &mut self.slopes;
        *third = (*third + (c - b)) * 0.5;
        *second = (*second + (b - a)) * 0.5;
        *first = (*first + (a - input)) * 0.5;
        let [recent, older, change] = &mut self.accelerations;
        *older = (*older + (*third - *second)) * 0.5;
        *recent = (*recent + (*second - *first)) * 0.5;
        *change = (*change + (*older - *recent)) * 0.5;
        (self.estimate + (a + *second + *change)) * 0.5
    }

    pub fn process(&mut self, input: f64, amount: f64) -> f64 {
        // At unity the predictor has no excitation and can sustain its
        // own DC estimate. Drain it without re-injecting that history.
        if amount == 1.0 {
            *self = Self {
                estimate: crate::math::release(self.estimate),
                ..Self::default()
            };
            return self.estimate;
        }
        // The distance from unity controls how much new audio excites
        // the predictor. A tiny excitation should not lock in its old bias.
        self.estimate = crate::math::release_near_dc(self.estimate, 1.0 - amount);
        let dry = input * (1.0 - amount) * 0.777;
        self.estimate = self.predict(dry * (1.0 - amount));
        let error = (dry - self.estimate).abs();
        self.gain = ((self.gain + error * amount * 8.0) * 0.5).min(amount * 0.5);
        self.estimate += dry * (1.0 - (0.68 + amount * 0.157));
        let corrected = self.gain * self.estimate + (1.0 - self.gain) * dry;
        self.samples = [corrected.clamp(-1.0, 1.0), self.samples[0], self.samples[1]];
        self.estimate
    }
}
