//! Verbity runs its input and output filters at the host rate and smooths
//! the individual feedback paths only when the delay network advances.

#[derive(Debug, Default)]
pub struct Lowpass([f64; 2]);

impl Lowpass {
    pub fn process(&mut self, input: [f64; 2], amount: f64) -> [f64; 2] {
        for (history, x) in self.0.iter_mut().zip(input) {
            if history.abs() < 1.18e-37 {
                *history = 0.0;
            }
            *history = crate::math::one_pole(*history, x, amount);
        }
        self.0
    }
}

/// A return holds the latest reflection and its previous smoothed value.
/// The network writes a new reflection after consuming the old one.
#[derive(Debug, Default, Copy, Clone)]
pub struct Return {
    reflection: f64,
    previous: f64,
}

impl Return {
    pub fn smooth(&mut self, amount: f64) -> f64 {
        self.previous = self.reflection * (1.0 - amount) + self.previous * amount;
        self.previous
    }

    pub fn reflect(&mut self, sample: f64) {
        self.reflection = sample;
    }
}

#[cfg(test)]
mod tests {
    use super::Return;
    #[test]
    fn feedback_retains_the_smoothed_value_between_ticks() {
        let mut line = Return::default();
        line.reflect(1.0);
        assert_eq!(line.smooth(0.5), 0.5);
        line.reflect(0.0);
        assert_eq!(line.smooth(0.25), 0.125);
    }
}
