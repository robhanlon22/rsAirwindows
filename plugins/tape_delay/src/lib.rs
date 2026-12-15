//! TapeDelay · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, tape};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeDelay",
    "rstpdl",
    &[
        Parameter::new("Dry", 1.0),
        Parameter::new("Wet", 0.0),
        Parameter::new("Delay", 0.5),
        Parameter::new("Feedbak", 0.0),
        Parameter::new("Lean/Ft", 1.0).linear(-1.0, 1.0),
        Parameter::new("Depth", 0.0)
            .curve(|x| (x * 29.0 + 3.0).floor())
            .unit("taps"),
    ],
);

const MAX_DELAY: usize = 44_000;
type Frame = [f64; 2];

struct Delay {
    frames: Box<[Frame]>,
    cursor: usize,
    end: usize,
    chase: usize,
}

impl Default for Delay {
    fn default() -> Self {
        Self {
            frames: vec![[0.0; 2]; MAX_DELAY + 1].into_boxed_slice(),
            cursor: 0,
            end: 0,
            chase: 0,
        }
    }
}

impl Delay {
    fn step_back(&mut self) {
        self.cursor = self.cursor.checked_sub(1).unwrap_or(self.end);
    }

    fn feedback(&self, input: Frame, amount: f64) -> Frame {
        let previous = self.frames[self.cursor];
        std::array::from_fn(|i| input[i] + previous[i] * amount)
    }

    fn write_and_read(&mut self, frame: Frame, target: usize) -> Frame {
        // Larger moves cross the threshold more often. Change length by
        // one sample per crossing, preserving the original reverse walk.
        self.chase += self.end.abs_diff(target);
        if self.chase > 9000 {
            if self.end > target {
                // A shorter loop writes the same sample at both positions.
                self.frames[self.cursor] = frame;
                self.end -= 1;
                self.step_back();
            } else {
                // A longer loop repeats the current read position.
                self.end += 1;
                self.cursor += 1;
            }
            self.chase = 0;
        }
        self.frames[self.cursor] = frame;
        self.step_back();
        self.frames[self.cursor]
    }
}

#[derive(Default)]
struct State {
    taps: tape::Fatness,
    delay: Delay,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.delay.frames.fill([0.0; 2]);
        self.delay.cursor = 0;
        self.delay.end = 0;
        self.delay.chase = 0;
        self.taps = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[dry, wet, delay, feedback, balance, depth] = params;
        let dry = f64::from(dry).powf(2.0);
        let wet = f64::from(wet).powf(2.0);
        let target = (MAX_DELAY as f32 * delay) as usize;
        let feedback = f64::from(feedback) * 1.3;
        let balance = f64::from(balance) * 2.0 - 1.0;
        let taps = (f64::from(depth) * 29.0 + 3.0).floor() as usize;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let write = self.delay.feedback(input, feedback);
            let colored = self.taps.process(write, balance, taps);
            // Regeneration can exceed unity. Bound only the feedback path.
            let stored = colored.map(|x| x.clamp(-4.0, 4.0));
            let delayed = self.delay.write_and_read(stored, target);
            let output = std::array::from_fn(|i| input[i] * dry + delayed[i] * wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Delay;

    #[test]
    fn resizing_preserves_the_write_at_each_wrap() {
        let mut delay = Delay::default();
        assert_eq!(delay.write_and_read([1.0; 2], 0), [1.0; 2]);
        delay.chase = 9000;
        assert_eq!(delay.write_and_read([2.0; 2], 1), [1.0; 2]);
        assert_eq!(delay.write_and_read([3.0; 2], 1), [2.0; 2]);
        delay.chase = 9000;
        assert_eq!(delay.write_and_read([4.0; 2], 0), [4.0; 2]);
        assert_eq!(delay.frames[..2], [[4.0; 2]; 2]);
    }
}
