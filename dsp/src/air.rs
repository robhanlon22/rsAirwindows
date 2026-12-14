//! Predict the ground component from four previous samples and
//! successive differences, then independently mix the residual air.
pub(crate) struct Gains {
    air: f64,
    ground: f64,
    ceiling: f64,
    balance: f64,
}

impl Gains {
    pub(crate) fn new(air: f32, ground: f32, scale: f64) -> Self {
        let mut air = f64::from(air) * 2.0;
        if air > 1.0 {
            air = air.powf(3.0 + scale.sqrt());
        }
        Self {
            air,
            ground: f64::from(ground) * 2.0,
            ceiling: 0.3 * scale.sqrt(),
            balance: 0.457 - 0.017 * scale,
        }
    }
}

#[derive(Default)]
pub(crate) struct Predictor {
    history: [f64; 4],
    gain: f64,
    ground: f64,
}

impl Predictor {
    pub(crate) fn process(&mut self, x: f64, gains: &Gains) -> f64 {
        let [a, b, c, d] = self.history;
        let deltas = [a - x, b - a, c - b, d - c];
        let [first, second, third] = std::array::from_fn(|i| deltas[i + 1] - deltas[i]);
        let recent = second - first;
        let prior = third - second;
        let predicted = -(a + deltas[2] + prior - (prior + recent) * 0.5);
        self.gain = (self.gain * 0.5 + (x - predicted).abs() * 0.5).min(gains.ceiling);
        self.history = [self.gain * predicted + x, a, b, c];
        let next = x - (predicted * 0.5 + x * gains.balance);
        let ground = (next + self.ground) * 0.5;
        self.ground = next;
        (x - ground) * gains.air + ground * gains.ground
    }
}
