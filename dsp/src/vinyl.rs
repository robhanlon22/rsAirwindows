//! Fractional moving averages of sample-to-sample velocity.
pub fn weights<const N: usize>(width: f64) -> [f64; N] {
    window(width, width)
}

/// Weight successive taps until the span is exhausted. Aura increases
/// the support without changing the divisor when its wet amount rises.
pub fn window<const N: usize>(span: f64, divisor: f64) -> [f64; N] {
    let mut remaining = span;
    std::array::from_fn(|_| {
        let tap = remaining.min(1.0);
        remaining -= tap;
        tap / divisor
    })
}

#[derive(Debug, Default)]
pub struct MovingAverage<const N: usize>([f64; N])
where
    [f64; N]: Default;

impl<const N: usize> MovingAverage<N>
where
    [f64; N]: Default,
{
    #[inline]
    pub fn push(&mut self, sample: f64, weights: &[f64; N]) -> f64 {
        const { assert!(N > 0) };
        self.0.rotate_right(1);
        self.0[0] = sample;
        let mut result = sample * weights[0];
        for (&value, &weight) in self.0[1..].iter().zip(&weights[1..]) {
            result += value * weight;
        }
        result
    }
}

#[derive(Debug, Default)]
pub struct Groove<const N: usize>
where
    [f64; N]: Default,
{
    previous: f64,
    velocity: MovingAverage<N>,
}

impl<const N: usize> Groove<N>
where
    [f64; N]: Default,
{
    pub fn correction(&mut self, sample: f64, weights: &[f64; N]) -> f64 {
        let delta = sample - self.previous;
        self.previous = sample;
        delta - self.velocity.push(delta, weights)
    }
}

#[derive(Debug, Default)]
pub struct Wear([[Groove<20>; 2]; 4]);
impl Wear {
    pub fn process(&mut self, mut frame: [f64; 2], weights: &[f64; 20], mix: [f64; 4]) -> [f64; 2] {
        for (stage, wet) in self.0.iter_mut().zip(mix) {
            if wet > 0.0 {
                frame = std::array::from_fn(|i| {
                    let dry = frame[i];
                    let worn = dry - stage[i].correction(dry, weights);
                    worn * wet + dry * (1.0 - wet)
                });
            }
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::{Groove, weights};
    #[test]
    fn fractional_window_weights_the_oldest_velocity() {
        let taps = weights::<4>(2.5);
        assert_eq!(taps, [0.4, 0.4, 0.2, 0.0]);
        let mut groove = Groove::default();
        assert_eq!(groove.correction(1.0, &taps), 0.6);
        assert_eq!(groove.correction(1.0, &taps), -0.4);
        assert_eq!(groove.correction(1.0, &taps), -0.2);
    }
}
