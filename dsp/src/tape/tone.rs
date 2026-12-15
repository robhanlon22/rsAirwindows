//! Interleaved tone and head stages shared by FromTape and ToTape5.
use crate::{clip, math};

/// All three banks contribute to the new value, always in A, B, C order.
#[derive(Debug)]
pub struct Roll {
    active: usize,
    weights: [f64; 3],
    amount: f64,
}

impl Roll {
    pub fn new(active: usize, spread: f64, amount: f64) -> Self {
        let mut weights = [spread / 2.0; 3];
        weights[active] = 1.0 - spread;
        Self {
            active,
            weights,
            amount,
        }
    }

    fn blend(&self, bank: &mut [f64; 3]) -> f64 {
        let [a, b, c] = self.weights;
        let mixed = a * bank[0] + b * bank[1] + c * bank[2];
        bank[self.active] = mixed;
        mixed
    }

    pub fn highs(&self, input: f64, mid: &mut [f64; 3]) -> f64 {
        mid[self.active] = mid[self.active] * (1.0 - self.amount) + input * self.amount;
        loss(input - self.blend(mid))
    }

    pub fn resonance(&self, input: f64, head: &mut [f64; 3], frequency: f64) -> f64 {
        head[self.active] += input * 0.05;
        math::cubic_feedback(&mut head[self.active], frequency);
        self.blend(head);
        head[0] + head[1] + head[2]
    }
}

/// The amount removed from the high band.
pub fn loss(highs: f64) -> f64 {
    let angle = (highs.abs() * clip::SINE_LIMIT).min(clip::SINE_LIMIT);
    (1.0 - angle.cos()).copysign(highs)
}

#[derive(Debug, Default)]
pub struct Subsonic([f64; 26]);

impl Subsonic {
    /// Accumulate the removed bass in series with any prior correction.
    /// Subtracting each stage directly from the output changes rounding.
    pub fn remove(&mut self, input: f64, amount: f64, mut correction: f64) -> f64 {
        let mut residual = input;
        for low in &mut self.0 {
            *low = *low * (1.0 - amount) + residual * amount;
            residual -= *low;
            correction += *low;
        }
        input - correction
    }
}
