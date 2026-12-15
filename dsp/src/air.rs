//! Predict the ground component from four previous samples and
//! successive differences, then independently mix the residual air.
#[derive(Debug)]
pub struct Gains {
    air: f64,
    ground: f64,
    tuning: Tuning,
}

#[derive(Debug)]
pub(crate) struct Tuning {
    ceiling: f64,
    balance: f64,
}

impl Tuning {
    pub(crate) fn new(scale: f64) -> Self {
        Self {
            ceiling: 0.3 * scale.sqrt(),
            balance: 0.457 - 0.017 * scale,
        }
    }
}

impl Gains {
    pub fn new(air: f32, ground: f32, scale: f64) -> Self {
        let mut air = f64::from(air) * 2.0;
        if air > 1.0 {
            air = air.powf(3.0 + scale.sqrt());
        }
        Self {
            air,
            ground: f64::from(ground) * 2.0,
            tuning: Tuning::new(scale),
        }
    }
}

#[derive(Debug, Default)]
pub struct Predictor {
    history: [f64; 4],
    gain: f64,
    ground: f64,
}

impl Predictor {
    pub fn process(&mut self, x: f64, gains: &Gains) -> f64 {
        let ground = self.ground(x, &gains.tuning);
        (x - ground) * gains.air + ground * gains.ground
    }

    // ConsoleX uses the averaged ground for a second split before
    // applying dynamics. Air3 and Air4 can remix the two bands here.
    pub(crate) fn ground(&mut self, x: f64, tuning: &Tuning) -> f64 {
        let [a, b, c, d] = self.history;
        let deltas = [a - x, b - a, c - b, d - c];
        let [first, second, third] = std::array::from_fn(|i| deltas[i + 1] - deltas[i]);
        let recent = second - first;
        let prior = third - second;
        let predicted = -(a + deltas[2] + prior - (prior + recent) * 0.5);
        self.gain = (self.gain * 0.5 + (x - predicted).abs() * 0.5).min(tuning.ceiling);
        self.history = [self.gain * predicted + x, a, b, c];
        let next = x - (predicted * 0.5 + x * tuning.balance);
        let ground = (next + self.ground) * 0.5;
        self.ground = next;
        ground
    }
}
