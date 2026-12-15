//! The guitar models split each stage into successive residual bands.
//! Keep the second position update, which uses the newly filtered sample.

pub mod amp;

#[derive(Debug, Clone, Copy, Default)]
struct Pole {
    position: f64,
    angle: f64,
}

impl Pole {
    fn process(&mut self, input: f64, f: f64) -> f64 {
        self.angle = self.angle * (1.0 - f) + (input - self.position) * f;
        let base = (self.position + self.angle * f) * (1.0 - f);
        let filtered = base + input * f;
        self.position = base + filtered * f;
        filtered
    }
}

/// Each stage splits a stereo frame into residual bands. Adjacent poles
/// use the same tuning with independent signal history.
#[derive(Debug)]
pub struct Stack<const N: usize, const STAGES: usize = 20> {
    stages: Box<[[[Pole; 2]; N]]>,
}

impl<const N: usize, const STAGES: usize> Default for Stack<N, STAGES> {
    fn default() -> Self {
        Self {
            stages: vec![[[Pole::default(); 2]; N]; STAGES].into_boxed_slice(),
        }
    }
}
impl<const N: usize, const STAGES: usize> Stack<N, STAGES> {
    pub fn clear(&mut self) {
        self.stages.fill([[Pole::default(); 2]; N]);
    }

    #[inline]
    pub fn equalize(
        &mut self,
        stage: usize,
        frame: [f64; 2],
        gains: &[f64],
        frequency: f64,
        tuning: f64,
    ) -> [f64; 2] {
        self.shape(stage, frame, gains, frequency, tuning, |_, _, x| x)
    }

    /// Shape each partial sum before adding the next band. The final
    /// gain applies to the low-frequency remainder after all N splits.
    #[inline]
    pub fn shape(
        &mut self,
        stage: usize,
        mut frame: [f64; 2],
        gains: &[f64],
        mut frequency: f64,
        tuning: f64,
        mut shape: impl FnMut(usize, usize, f64) -> f64,
    ) -> [f64; 2] {
        let mut sum = [0.0; 2];
        for (band, (pair, &gain)) in self.stages[stage].iter_mut().zip(gains).enumerate() {
            for ch in 0..2 {
                let low = pair[ch].process(frame[ch], frequency);
                sum[ch] = shape(ch, band, sum[ch] + (frame[ch] - low) * gain);
                frame[ch] = low;
            }
            frequency *= tuning;
        }
        std::array::from_fn(|ch| sum[ch] + frame[ch] * gains[N])
    }
}

#[derive(Debug)]
pub struct Deluxe<const N: usize> {
    pub drive: f64,
    pub pad: f64,
    pub gains: [f64; N],
}

impl Deluxe<13> {
    /// PointyDeluxe and PunchyDeluxe use the strongest band for drive.
    pub fn from_bands(params: &[f32; 10]) -> Self {
        let mut gains = [1.0; 13];
        let mut drive: f64 = 1.0;
        let mut pad: f64 = 1.0;
        for (gain, &control) in gains[1..11].iter_mut().zip(params) {
            *gain = (f64::from(control) * 2.0).sqrt();
            drive = drive.max(*gain);
            pad = pad.min(*gain);
        }
        gains[0] = ((1.0 + gains[1]) * 0.5).min(gains[1]);
        Self {
            gains,
            drive,
            pad: pad.sqrt(),
        }
    }
}

impl Deluxe<15> {
    /// Both second-generation models tilt the bands from the first updated
    /// gain. They differ in how the top control sets the starting point.
    pub fn tilted(params: &[f32; 10], top: f64) -> Self {
        let mut gains = [1.0; 15];
        let step = (f64::from(params[9]) + 0.5 - top) * 0.1;
        gains[1] = (top + step).max(0.0);
        for j in 2..15 {
            gains[j] = (gains[1] + step * j as f64).max(0.0);
        }
        let mut drive = gains[1];
        for (gain, &control) in gains[2..10].iter_mut().zip(&params[1..9]) {
            *gain *= f64::from(control) + 0.5;
            drive = drive.max(*gain);
        }
        let pad = if drive > 1.0 {
            (1.0 / drive).sqrt()
        } else {
            1.0
        };
        Self { gains, drive, pad }
    }
}
pub fn voicing(params: &[f32; 10]) -> [f64; 10] {
    let mut gains = [0.0; 10];
    for (pair, &control) in gains.chunks_exact_mut(2).zip(&params[1..6]) {
        pair[0] = (f64::from(control) * 2.0).sqrt();
    }
    for i in (1..9).step_by(2) {
        gains[i] = (gains[i - 1] + gains[i + 1]) * 0.5;
    }
    gains[9] = gains[8];
    gains
}

#[derive(Debug)]
pub struct Speaker {
    low: [Pole; 35],
    high: [Pole; 35],
}

impl Default for Speaker {
    fn default() -> Self {
        Self {
            low: [Pole::default(); 35],
            high: [Pole::default(); 35],
        }
    }
}

impl Speaker {
    pub fn process(&mut self, mut x: f64, low: f64, high: f64) -> f64 {
        let mut bass = x;
        let depth = 3.0 + low * 32.0;
        for pole in &mut self.low[..depth.ceil() as usize] {
            bass = pole.process(bass, low);
            x -= bass * (1.0 / depth);
        }
        for pole in &mut self.high[..(3.0 + high * 32.0).ceil() as usize] {
            x = pole.process(x, high);
        }
        x
    }
}

#[derive(Debug, Default)]
pub struct Gate {
    negative: bool,
    crossing: i32,
    release: f64,
    level: f64,
}

impl Gate {
    pub fn track(&mut self, x: f64, threshold: f64) {
        if x > 0.0 {
            if self.negative {
                self.crossing = 66;
            }
            self.negative = false;
        } else {
            self.crossing = (self.crossing + 1).min(220);
            self.negative = true;
        }
        let trigger = if self.level == 0.0 {
            x.abs() > threshold && self.release == 0.0
        } else {
            x.abs() > threshold * 1.1 && self.release < f64::from(self.crossing)
        };
        self.release = if trigger {
            f64::from(self.crossing)
        } else {
            (self.release - 0.028331119964586).max(0.0)
        };
    }

    pub fn apply(&mut self, x: f64) -> f64 {
        self.level = self.release.min(1.0);
        if self.level == 0.0 {
            0.0
        } else if self.level == 1.0 {
            x
        } else {
            x * self.level + (1.0 - x.abs().cos()).copysign(x) * (1.0 - self.level)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_clear_keeps_storage_and_erases_channel_history() {
        let mut stack = Stack::<2, 3>::default();
        let address = stack.stages.as_ptr();
        let gains = [0.3, 0.7, 1.0];

        let impulse = [0.0, 1.0];
        let first = stack.equalize(2, impulse, &gains, 0.8, 0.65);
        let [left, right] = stack.equalize(2, [0.0; 2], &gains, 0.8, 0.65);
        assert_eq!(left, 0.0);
        assert_ne!(right, 0.0);
        stack.clear();
        assert_eq!(stack.stages.as_ptr(), address);
        assert_eq!(stack.equalize(2, impulse, &gains, 0.8, 0.65), first);
    }

    #[test]
    fn tilted_bands_use_the_updated_first_gain() {
        let mut params = [0.5; 10];
        params[9] = 1.0;
        let voicing = Deluxe::tilted(&params, 1.0);
        assert_eq!(voicing.gains[1], 1.05);
        assert_eq!(voicing.gains[2], 1.05 + 0.05 * 2.0);
    }
}
