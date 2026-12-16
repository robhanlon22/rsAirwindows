//! Level-dependent sub-bass cascade used in SubTight, consoles and reverbs.

/// Each stage inverts the lowest frequencies. The caller chooses polarity
/// and gain for the bass path before mixing it with the original signal.
#[inline]
pub fn extract(mut sample: f64, stages: &mut [f64]) -> f64 {
    for state in stages {
        // A large return must not turn the stored state into a growing
        // feedback loop. A zero trim can leave it decaying without dither.
        let gain = (0.5 + (sample * 0.5).abs()).min(1.0);
        sample = *state + (*state - sample).sin() * gain;
        let next = sample * gain;
        // Reserve 16 exponent bits for a depth change in SubTight.
        // A float-sized floor would also change the dither on quiet tails.
        *state = if next.abs() < f64::MIN_POSITIVE * 65536.0 {
            0.0
        } else {
            next
        };
    }
    sample.clamp(-0.25, 0.25)
}

/// Fixed stereo cascade with the 24 dB boost used by ConsoleLA, ConsoleMC
/// and ClearCoat.
#[derive(Debug)]
pub struct Filter<const N: usize>([[f64; N]; 2]);

impl<const N: usize> Default for Filter<N> {
    fn default() -> Self {
        Self([[0.; N]; 2])
    }
}

impl<const N: usize> Filter<N> {
    #[inline]
    pub fn process(&mut self, input: [f64; 2], trim: f64) -> [f64; 2] {
        std::array::from_fn(|i| extract(input[i] * trim, &mut self.0[i]) * 16.)
    }
    #[inline]
    pub fn subtract(&mut self, input: [f64; 2], trim: f64) -> [f64; 2] {
        let sub = self.process(input, trim);
        std::array::from_fn(|i| input[i] - sub[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_undriven_pole_settles_before_subnormals() {
        let mut state = [0.125];
        for _ in 0..4096 {
            extract(0., &mut state);
        }
        assert_eq!(state, [0.]);
    }
    #[test]
    fn more_stages_double_the_low_frequency_gain_and_flip_polarity() {
        let mut stages = [0.; 4];
        for len in 1..=stages.len() {
            let mut sample = 0.;
            for _ in 0..512 {
                sample = extract(1e-9, &mut stages[..len]);
            }
            let expected = 1e-9 * (-2_f64).powi(len as i32);
            assert!((sample - expected).abs() < 1e-14);
        }
    }
}
