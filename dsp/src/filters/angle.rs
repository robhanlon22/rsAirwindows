//! Position and slope filters shared by the consoles and guitar processors.
use crate::math;

#[derive(Debug, Clone, Copy, Default)]
pub struct Pole {
    position: f64,
    angle: f64,
}

impl Pole {
    /// Keep the second position update, which uses the newly filtered sample.
    #[inline]
    pub fn filter(&mut self, input: f64, frequency: f64) -> f64 {
        self.angle = self.angle * (1.0 - frequency) + (input - self.position) * frequency;
        let prediction = (self.position + self.angle * frequency) * (1.0 - frequency);
        let output = prediction + input * frequency;
        self.position = prediction + output * frequency;
        output
    }

    fn release(&mut self) -> f64 {
        self.angle = math::release(self.angle);
        self.position = math::release(self.position);
        self.position
    }
}

/// History survives short depth changes. After 2,048 idle frames, reopening
/// the stage would replay part of an earlier note. Track each falling edge
/// separately so modulating one stage does not keep deeper stages alive.
#[derive(Debug)]
pub(crate) struct Depth<const N: usize> {
    active: usize,
    frame: usize,
    idle_since: [usize; N],
}

impl<const N: usize> Default for Depth<N> {
    fn default() -> Self {
        Self {
            active: 0,
            frame: 0,
            idle_since: [0; N],
        }
    }
}

impl<const N: usize> Depth<N> {
    #[inline]
    pub(crate) fn advance(&mut self, count: usize, frames: usize, mut retire: impl FnMut(usize)) {
        if count < self.active {
            self.idle_since[count..self.active].fill(self.frame);
        } else {
            for stage in self.active..count {
                if self.frame.wrapping_sub(self.idle_since[stage]) >= 2048 {
                    retire(stage);
                }
            }
        }
        self.active = count;
        self.frame = self.frame.wrapping_add(frames);
    }
}

/// A variable-depth split used in AngleEQ and the guitar speaker sections.
#[derive(Debug)]
pub struct Bank {
    poles: [Pole; 35],
    depth: Depth<35>,
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            poles: [Pole::default(); 35],
            depth: Depth::default(),
        }
    }
}

impl Bank {
    /// Return the high-pass residual and the last low-pass output.
    #[inline]
    pub fn split(&mut self, mut sample: f64, frequency: f64) -> (f64, f64) {
        let depth = 3.0 + frequency * 32.0;
        let count = (depth.ceil() as usize).min(self.poles.len());
        self.depth
            .advance(count, 1, |stage| self.poles[stage] = Pole::default());
        let mut high = sample;
        for pole in &mut self.poles[..count] {
            // At a closed cutoff both position and angle would hold forever.
            sample = if 1.0 - frequency == 1.0 {
                pole.release()
            } else if sample == 0.0 && pole.position.abs() < 1.18e-37 && pole.angle.abs() < 1.18e-37
            {
                // A closed guitar gate sends exact zeros. Stop each pole's
                // tail before its recursive updates can enter subnormal range.
                *pole = Pole::default();
                0.0
            } else {
                pole.filter(sample, frequency)
            };
            high -= sample * (1.0 / depth);
        }
        (high, sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_time_is_per_stage_and_independent_of_block_size() {
        let mut depth = Depth::<3>::default();
        let mut expired = Vec::new();
        let mut process = |count, frames| depth.advance(count, frames, |stage| expired.push(stage));
        process(3, 64);
        process(1, 1024);
        process(2, 1);
        process(0, 1023);
        process(3, 256);
        assert_eq!(expired, [2]);
    }
}
