//! Compresaturator · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Compresaturator",
    "rscmsr",
    &[
        Parameter::new("Drive", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Clamp", 0.5).linear(0.0, 100.0).unit("%"),
        Parameter::new("Expand", 0.5)
            .curve(|x| x * x * 5000.0)
            .unit("sa"),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    channels: [Window; 2],
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Window {
    samples: Box<[f32]>,
    cursor: usize,
    width: usize,
    sum: f64,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            samples: vec![0.0; 5000].into_boxed_slice(),
            cursor: 0,
            width: 500,
            sum: 0.0,
        }
    }
}

impl Window {
    fn reset(&mut self) {
        self.samples.fill(0.0);
        self.cursor = 0;
        self.width = 500;
        self.sum = 0.0;
    }

    fn leaving(&self) -> f64 {
        f64::from(self.samples[(self.cursor + self.width) % self.samples.len()])
    }

    fn push(&mut self, spill: f64, target: usize, seed: u32) {
        // The mirrored line writes before reading. At the full width the
        // current sample is also the one that leaves the window.
        // A finite input can overflow this f32 tap. Keep the running sum
        // finite when that same tap is eventually subtracted.
        let limit = f64::from(f32::MAX);
        let tap = spill.clamp(-limit, limit) as f32;
        self.samples[self.cursor] = tap;
        self.sum += f64::from(tap);
        let random = f64::from(seed) / noise::UINT_MAX;
        if target as f64 * random > self.width as f64 {
            self.width += 1;
        } else {
            self.sum -= self.leaving();
            if target < self.width {
                self.width -= 1;
                self.sum -= self.leaving();
            }
        }
        self.sum = self.sum.max(0.0);
        self.cursor = self.cursor.checked_sub(1).unwrap_or(self.samples.len() - 1);
    }

    fn process(&mut self, input: f64, seed: u32, s: &Settings) -> f64 {
        let speed = (1.0 + self.sum / self.width as f64 * s.strength).max(1.0);
        let gain = s.drive / speed;
        let sample = input * gain;
        if sample.abs() < 0.01 {
            self.sum *= 0.9999;
        }
        let target = if sample.abs() > clip::SINE_LIMIT {
            8
        } else {
            s.width
        };
        let shaped = clip::sine(sample);
        let reference = if gain < 1.0 { sample } else { input };
        let spill = reference.abs() - shaped.abs();
        self.push(spill * s.strength, target, seed);
        shaped * s.output
    }
}

struct Settings {
    drive: f64,
    strength: f64,
    width: usize,
    output: f64,
    wet: f64,
}

impl Settings {
    fn new(&[drive, clamp, expand, output, wet]: &[f32; 5], precision: Precision) -> Self {
        // The original float path cubes expansion, the double path squares it.
        // Both round the control arithmetic to float before truncation.
        let squared = expand * expand;
        let curve = if precision.is_single() {
            squared * expand
        } else {
            squared
        };
        let width = ((curve * 5000.0) as usize).max(50);
        let amount = f64::from(clamp) * 2.0;
        Self {
            drive: 10.0_f64.powf((f64::from(drive) * 24.0 - 12.0) / 20.0),
            strength: amount + width as f64 / 3000.0 * amount,
            width,
            output: f64::from(output),
            wet: f64::from(wet),
        }
    }
}

fn dither(sample: f64, seed: u32) -> f64 {
    let exponent = noise::exponent(f64::from(sample as f32));
    // This processor interprets the seed as a signed 32-bit integer.
    sample + f64::from(seed as i32) * 5.960464655174751e-36 * 2.0_f64.powf(f64::from(exponent + 62))
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.reset();
        }
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params, precision);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let seeds = [self.noise.left, self.noise.right];
            let frame =
                std::array::from_fn(|i| self.channels[i].process(dry[i], seeds[i], &settings));
            let [left, right] = math::mix(dry, frame, settings.wet);
            self.noise.advance();
            [*l, *r] = if precision.is_single() {
                [
                    dither(left, self.noise.left),
                    dither(right, self.noise.right),
                ]
            } else {
                [left, right]
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overflow_of_one_float_tap_cannot_poison_the_gain_detector() {
        let params = [1.0, 1.0, 0.0, 1.0, 1.0];
        for precision in [Precision::Single, Precision::Double] {
            let mut state = State::default();
            let mut left = [0.125; 1024];
            let mut right = [-0.125; 1024];
            left[0] = f64::from(f32::MAX);
            right[0] = -left[0];
            state.render(precision, 44100.0, &params, &mut left, &mut right);
            assert!(left.iter().chain(&right).all(|sample| sample.is_finite()));
            assert!(left[1023] > 0.01 && right[1023] < -0.01);
        }
    }

    #[test]
    fn moving_window_wraps_and_shrinks_by_removing_two_taps() {
        let mut window = Window {
            width: 3,
            ..Default::default()
        };
        let storage = window.samples.as_ptr();
        for x in [1.0, 2.0, 3.0] {
            window.push(x, 3, 0);
        }
        assert_eq!(window.sum, 6.0);
        window.push(4.0, 2, 0);
        assert_eq!((window.sum, window.width), (7.0, 2));
        window.push(5.0, 3, u32::MAX);
        assert_eq!((window.sum, window.width), (12.0, 3));
        window.reset();
        assert_eq!(window.samples.as_ptr(), storage);
        assert_eq!((window.sum, window.width, window.cursor), (0.0, 500, 0));
        assert!(window.samples.iter().all(|&x| x == 0.0));
    }

    #[test]
    fn full_width_reads_the_newly_written_mirror() {
        let mut window = Window {
            width: 5000,
            ..Default::default()
        };
        window.push(1.0, 5000, 0);
        assert_eq!(window.sum, 0.0);
    }
}
