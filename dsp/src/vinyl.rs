//! Fractional moving averages of sample-to-sample velocity.
pub(crate) fn weights<const N: usize>(width: f64) -> [f64; N] {
    let mut remaining = width;
    std::array::from_fn(|_| {
        let tap = remaining.min(1.0);
        remaining -= tap;
        tap / width
    })
}

#[derive(Default)]
pub(crate) struct Groove<const N: usize>
where
    [f64; N]: Default,
{
    previous: f64,
    velocity: [f64; N],
}

impl<const N: usize> Groove<N>
where
    [f64; N]: Default,
{
    pub(crate) fn correction(&mut self, sample: f64, weights: &[f64; N]) -> f64 {
        let delta = sample - self.previous;
        self.previous = sample;
        self.velocity.rotate_right(1);
        self.velocity[0] = delta;
        let mut average = delta * weights[0];
        for (&speed, &weight) in self.velocity[1..].iter().zip(&weights[1..]) {
            average += speed * weight;
        }
        delta - average
    }
}

#[derive(Default)]
pub(crate) struct Wear([[Groove<20>; 2]; 4]);
impl Wear {
    pub(crate) fn process(
        &mut self,
        mut frame: [f64; 2],
        weights: &[f64; 20],
        mix: [f64; 4],
    ) -> [f64; 2] {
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
    use super::{weights, Groove};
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
