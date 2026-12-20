//! TapeDelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, tape::fatness};
use metadata::MAX_DELAY;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Calibrated<State, 6, State>,
    6,
    0b111,
    airwindows_dsp::ramp::Reversible<0b100>,
>;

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
                // Growth can expose an old slot away from the write head.
                self.frames[self.end] = [0.0; 2];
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
    filter: fatness::Filter,
    delay: Delay,
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<6> for State {
    fn direct(input: [f64; 2], controls: &[f32; 6]) -> [f64; 2] {
        let level = f64::from(controls[0]).powf(2.);
        input.map(|x| noise::flush_tiny(x) * level)
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        // Only slot zero is reachable until the loop grows. Each
        // additional slot is initialized when it enters the loop.
        self.delay.frames[0] = [0.0; 2];
        self.delay.cursor = 0;
        self.delay.end = 0;
        self.delay.chase = 0;
        self.filter = Default::default();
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
        let target = metadata::delay_samples(delay);
        let feedback = f64::from(feedback) * 1.3;
        let tone = fatness::Settings::new(balance, depth);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let write = self.delay.feedback(input, feedback);
            let colored = self.filter.process(write, tone);
            // Regeneration can exceed unity. Retire an inaudible tail at
            // the input guard floor before a later gain increase revives it.
            let stored = colored.map(|x| noise::flush_tiny(x).clamp(-4.0, 4.0));
            let delayed = self.delay.write_and_read(stored, target);
            let output = std::array::from_fn(|i| input[i] * dry + delayed[i] * wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Delay, Kernel, State};

    #[test]
    fn reset_starts_at_zero_and_clears_each_slot_before_reuse() {
        let mut effect = State::default();
        effect.delay.frames.fill([0.375; 2]);
        effect.delay.chase = 9000;
        effect.delay.end = 7;
        effect.delay.cursor = 4;
        effect.reset();
        let delay = &mut effect.delay;
        assert_eq!((delay.cursor, delay.end, delay.chase), (0, 0, 0));
        for end in 1..=16 {
            assert_eq!(delay.feedback([0.; 2], 1.), [0.; 2]);
            delay.chase = 9000;
            assert_eq!(delay.write_and_read([0.; 2], end), [0.; 2]);
            assert_eq!(delay.frames[end], [0.; 2]);
        }
    }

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
