//! BlockParty and PurestSquish combine one detector on a three-sample
//! cycle with one on a two-sample cycle. The previous combined gain
//! steers both the release time and the next pair of corrections.
use super::pressure::Envelope;

pub fn threshold(amount: f32) -> f64 {
    1.01 - (1.0 - (1.0 - f64::from(amount) * 0.5).powf(4.0))
}

pub fn makeup(threshold: f64) -> (f64, f64) {
    let inverse = 1.0 / threshold;
    let output = inverse.sqrt();
    ((inverse + output) * 0.5, output)
}

#[derive(Debug, Default)]
pub struct Compressor {
    phase: usize,
    primary: [Envelope; 3],
    secondary: [Envelope; 2],
    gain: Gain,
}

#[derive(Debug)]
struct Gain {
    primary: f64,
    secondary: f64,
    combined: f64,
}

impl Default for Gain {
    fn default() -> Self {
        Self {
            primary: 1.0,
            secondary: 1.0,
            combined: 1.0,
        }
    }
}

impl Gain {
    fn combine(&mut self, primary: f64, secondary: f64, second_bank: f64) -> f64 {
        let a = primary.powf(2.0);
        // The original always squares detector E, even on detector D's
        // turn. The linear term uses the detector that just ran.
        let b = second_bank.powf(2.0);
        let gain = (self.primary + a + self.secondary + b) * 0.25;
        self.primary = a * (1.0 - self.combined) + primary * self.combined;
        self.secondary = b * (1.0 - self.combined) + secondary * self.combined;
        self.combined = gain;
        gain
    }
}

impl Compressor {
    pub fn process(
        &mut self,
        scale: f64,
        mut detect: impl FnMut(usize) -> (f64, Option<f64>),
    ) -> f64 {
        let release = self.gain.combined * 32768.0 / scale;
        let fastest = release.sqrt();
        let primary = self.phase % 3;
        let secondary = self.phase % 2;
        self.phase = (self.phase + 1) % 6;
        let (level, target) = detect(primary);
        let a = self.primary[primary].follow(level, target, release, fastest);
        let (level, target) = detect(secondary + 3);
        let b = self.secondary[secondary].follow(level, target, release, fastest);
        self.gain.combine(a, b, self.secondary[1].gain())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staggered_detectors_share_a_six_frame_cycle() {
        let mut compressor = Compressor::default();
        let mut visits = Vec::new();
        for _ in 0..7 {
            let gain = compressor.process(1.0, |bank| {
                visits.push(bank);
                (0.0, None)
            });
            assert_eq!(gain, 1.0);
        }
        assert_eq!(visits, [0, 3, 1, 4, 2, 3, 0, 4, 1, 3, 2, 4, 0, 3]);
    }

    #[test]
    fn second_detector_supplies_the_square_on_both_phases() {
        let mut gain = Gain::default();
        assert_eq!(gain.combine(0.5, 0.25, 1.0), 0.8125);
        assert_eq!(gain.secondary, 0.25);
        assert_eq!(gain.combine(1.0, 0.5, 0.5), 0.5);
    }
}
