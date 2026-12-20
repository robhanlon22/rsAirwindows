//! Srsly derives a stereo correction from three mid bands, two side
//! bands and two more bands per channel after subtracting the center.
use super::{Bandpass, Coefficients, Feedback};
use crate::biquad::TransposedState;

#[derive(Debug)]
pub struct Tuning {
    mid: [Coefficients; 3],
    side: [Coefficients; 2],
    isolated: [Coefficients; 2],
    mid_depth: f64,
    side_depth: f64,
    nonlinearity: f64,
}

impl Tuning {
    fn new(rate: f64, center: f64, space: f64, q: f64, nonlinearity: f64) -> Self {
        let rate = rate.max(22000.0);
        let q = q + 0.25;
        let center_q = 15.0 - center * 10.0;
        let space_q = (21.0 - space * 15.0) * q;
        let band = |hz: f64, resonance| {
            Coefficients::tune::<Bandpass>(hz / rate, super::matched_q(hz, rate, resonance))
        };
        Self {
            mid: [
                band(2000.0, center_q * 0.25 * q),
                band(7000.0, center_q * q),
                band(10000.0, center_q * q),
            ],
            // These side bands follow Center. Space sets the isolated pair's Q.
            side: [band(3000.0, center_q * q), band(5000.0, center_q * q)],
            isolated: [band(3000.0, space_q), band(7000.0, space_q)],
            mid_depth: center.powf(2.0) * 2.0,
            side_depth: space.powf(2.0) * 2.0,
            nonlinearity,
        }
    }

    fn filter<const N: usize>(
        &self,
        history: &mut [TransposedState; N],
        coefficients: [Coefficients; N],
        x: f64,
    ) -> [f64; N] {
        std::array::from_fn(|index| {
            let mut coeff = coefficients[index];
            if self.nonlinearity != 0.0 {
                coeff = coeff.driven_bandpass(x, self.nonlinearity);
            }
            history[index].bandpass(x, coeff)
        })
    }
}

#[derive(Debug, Default)]
pub struct Spatial {
    mid: [TransposedState; 3],
    side: [TransposedState; 2],
    isolated: [[TransposedState; 2]; 2],
    previous: Option<[f64; 4]>,
}

impl Spatial {
    pub fn prepare(
        &mut self,
        rate: f64,
        center: f64,
        space: f64,
        q: f64,
        nonlinearity: f64,
    ) -> Tuning {
        let next = Tuning::new(rate, center, space, q, nonlinearity);
        if let Some([old_rate, center, space, q]) = self.previous.replace([rate, center, space, q])
            && old_rate != rate
        {
            self.change_rate(&Tuning::new(old_rate, center, space, q, 0.), &next);
        }
        next
    }

    #[cold]
    fn change_rate(&mut self, old: &Tuning, next: &Tuning) {
        // Nonlinearity moves the numerator only.
        transfer(&mut self.mid, &old.mid, &next.mid);
        transfer(&mut self.side, &old.side, &next.side);
        for channel in &mut self.isolated {
            transfer(channel, &old.isolated, &next.isolated);
        }
    }

    pub fn correction(&mut self, input: [f64; 2], tuning: &Tuning) -> [f64; 2] {
        let mid = input[0] + input[1];
        let side = input[0] - input[1];
        let [m2, m7, m10] = tuning.filter(&mut self.mid, tuning.mid, mid);
        let [s3, s5] = tuning.filter(&mut self.side, tuning.side, side);
        let center = (m2 - m7 * 2.0 - m10 * 2.0) * tuning.mid_depth;
        let spread = (s3 * 2.0 - s5 * 5.0 + side * tuning.side_depth) * tuning.side_depth;
        let correction = [(center + spread) / 2.0, (center - spread) / 2.0];
        std::array::from_fn(|ch| {
            let isolated = input[ch] - mid * 0.5;
            let [low, high] = tuning.filter(&mut self.isolated[ch], tuning.isolated, isolated);
            correction[ch] + (low + high * 3.0) * tuning.side_depth
        })
    }
}

fn transfer<const N: usize>(
    states: &mut [TransposedState; N],
    old: &[Coefficients; N],
    next: &[Coefficients; N],
) {
    for i in 0..N {
        Feedback::transfer(
            old[i].feedback,
            next[i].feedback,
            std::slice::from_mut(&mut states[i]),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolated_filters_cancel_for_equal_inputs_even_when_driven() {
        let mut spatial = Spatial::default();
        let settings = spatial.prepare(44100.0, 0.0, 1.0, 0.5, 1.0);
        for value in [0.1, 0.5, -0.5, 0.0] {
            assert_eq!(spatial.correction([value; 2], &settings), [0.0; 2]);
        }
    }

    #[test]
    fn linear_correction_preserves_anti_phase() {
        let mut spatial = Spatial::default();
        let settings = spatial.prepare(96000.0, 0.55, 0.65, 0.5, 0.0);
        for value in [0.75, -0.2, 0.0, 0.0] {
            let [l, r] = spatial.correction([value, -value], &settings);
            assert_eq!(l, -r);
        }
    }
}
