//! PhaseNudge · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, ramp::Switch};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Return<State, 2, 1, false>, 2, 0b10>;

const MAX_DELAY: usize = 1501;
// Tap zero is a real setting. Only startup and reset lack a target.
const UNTUNED: i32 = -1;
const GAIN: f64 = 0.6180339887498949;

#[derive(Debug)]
struct State {
    left: Box<[f64]>,
    right: Box<[f64]>,
    cursor: i32,
    last: i32,
    zero: [f64; 2],
    delayed: Switch,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            left: vec![0.0; MAX_DELAY + 1].into_boxed_slice(),
            right: vec![0.0; MAX_DELAY + 1].into_boxed_slice(),
            cursor: 1,
            last: UNTUNED,
            zero: [0.; 2],
            delayed: Switch::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn retune(&mut self, target: i32) {
        // The endpoints differ by 1,501 taps.
        // Only snap to the first preset. On subsequent moves initialize
        // every returning tap before the feedback loop can read it.
        if self.last == UNTUNED {
            self.last = target;
        } else if self.last < target {
            self.last += 1;
            let end = self.last as usize;
            for line in [&mut self.left, &mut self.right] {
                line[end] = (line[0] + line[end - 1]) * 0.5;
            }
        } else if self.last > target {
            self.last -= 1;
            let end = self.last as usize;
            for line in [&mut self.left, &mut self.right] {
                line[end] = (line[0] + line[end]) * 0.5;
            }
        }
    }

    fn allpass(&mut self, input: [f64; 2]) -> [f64; 2] {
        let write = self.cursor as usize;
        self.cursor -= 1;
        if self.cursor < 0 || self.cursor > self.last {
            self.cursor = self.last;
        }
        let read = self.cursor as usize;
        let process = |line: &mut [f64], sample: f64| {
            let send = sample - line[read] * GAIN;
            // At zero delay the return includes the value just written.
            line[write] = send;
            send * GAIN + line[read]
        };
        [
            process(&mut self.left, input[0]),
            process(&mut self.right, input[1]),
        ]
    }
}

fn delay_tap(phase: f64) -> i32 {
    (phase.powi(3) * MAX_DELAY as f64) as i32
}

fn drive(input: f64) -> f64 {
    (input * 0.25).sin()
}

fn restore(sample: f64) -> f64 {
    let correction = 1.0 - sample.cos();
    (sample - correction.copysign(sample)) * 4.
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.left.fill(0.0);
        self.right.fill(0.0);
        self.cursor = 1;
        self.last = UNTUNED;
        self.zero = [0.; 2];
        self.delayed = Switch::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [phase, _] = params.map(f64::from);
        let target = delay_tap(phase);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // At zero the read aliases this sample's write, changing
            // the allpass equation. Keep its one-pole history live and
            // blend only that boundary. Longer taps still walk by one.
            let input = dry.map(drive);
            let level = self
                .delayed
                .advance(target > 0 || self.last > 1, sample_rate);
            if self.last == 1 && level == 0. {
                self.cursor = 0;
                [self.left[0], self.right[0]] = self.zero;
            }
            self.retune(target.max(i32::from(level > 0.)));
            let mut frame = self.allpass(input);
            if self.last == 0 {
                self.zero = [self.left[0], self.right[0]];
            } else {
                self.zero = std::array::from_fn(|ch| input[ch] - self.zero[ch] * GAIN);
                if level < 1. {
                    frame = math::mix(self.zero.map(|x| x * (1. + GAIN)), frame, level);
                }
            }
            let output = frame.map(restore);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cubing_selects_the_upstream_tap_at_every_transition() {
        for step in 1..=MAX_DELAY {
            let center = (step as f64 / MAX_DELAY as f64).cbrt() as f32;
            for control in [center.next_down(), center, center.next_up().min(1.)] {
                let phase = f64::from(control);
                let expected = (phase.powf(3.0) * 1501.0) as i32;
                assert_eq!(delay_tap(phase), expected, "step {step} at {phase}");
            }
        }
    }
}
