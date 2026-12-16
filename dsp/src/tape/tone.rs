//! Interleaved tone and head stages shared by FromTape and ToTape5.
use crate::{bass::resonance::Phase, clip, math, noise};

/// All three banks contribute to the new value, always in A, B, C order.
#[derive(Debug)]
pub struct Roll {
    phase: Phase,
    amount: f64,
}

impl Roll {
    pub fn new(active: usize, spread: f64, amount: f64) -> Self {
        Self {
            phase: Phase::new(active, spread),
            amount,
        }
    }

    pub fn highs(&self, input: f64, mid: &mut [f64; 3]) -> f64 {
        let active = self.phase.active();
        mid[active] = math::one_pole(mid[active], input, self.amount);
        mid[active] = noise::flush_tiny(self.phase.mix(mid));
        loss(input - mid[active])
    }

    pub fn resonance(&self, input: f64, head: &mut [f64; 3], frequency: f64) -> f64 {
        self.phase.drive(head, input * 0.05, frequency);
        head[0] + head[1] + head[2]
    }
}

/// The amount removed from the high band.
pub fn loss(highs: f64) -> f64 {
    let angle = (highs.abs() * clip::SINE_LIMIT).min(clip::SINE_LIMIT);
    (1.0 - angle.cos()).copysign(highs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tape_roll_off_settles_before_its_state_goes_subnormal() {
        let mut mid = [0.25; 3];
        for n in 0..4096 {
            let roll = Roll::new(n % 3, 0.06, 0.55);
            roll.highs(0., &mut mid);
            assert!(mid.iter().all(|x| !x.is_subnormal()), "frame {n}, {mid:?}");
        }
        assert_eq!(mid, [0.; 3]);
    }
}
