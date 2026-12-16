//! Compresaturator · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, delay::History, math, noise};
use metadata::{MAX_EXPAND, expansion_samples};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [Window; 2],
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Window {
    samples: History<f32, MAX_EXPAND>,
    width: usize,
    sum: f64,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            samples: History::default(),
            width: 500,
            sum: 0.0,
        }
    }
}

impl Window {
    fn reset(&mut self) {
        self.samples.reset();
        self.width = 500;
        self.sum = 0.0;
    }

    fn leaving(&self) -> f64 {
        f64::from(self.samples.at(self.width - 1))
    }

    fn push(&mut self, spill: f64, target: usize, seed: u32) {
        // A finite input can overflow this f32 tap. Keep the running sum
        // finite when that same tap is eventually subtracted.
        let limit = f64::from(f32::MAX);
        let tap = spill.clamp(-limit, limit) as f32;
        self.sum += f64::from(tap);
        if target > self.width
            && target as f64 * (f64::from(seed) / noise::UINT_MAX) > self.width as f64
        {
            self.width += 1;
        } else {
            self.sum -= self.leaving();
            if target < self.width {
                self.width -= 1;
                self.sum -= self.leaving();
            }
        }
        // At maximum Expand the incoming and retiring samples share a
        // slot. Preserve the oldest tap through both possible removals.
        self.samples.push(tap);
        self.sum = self.sum.max(0.0);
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
    fn new(&[drive, clamp, expand, output, wet]: &[f32; 5]) -> Self {
        let width = expansion_samples(expand);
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
    // This processor interprets the seed as a signed 32-bit integer.
    sample + f64::from(seed as i32) * 5.960464655174751e-36 * noise::float_dither_scale(sample)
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
        let settings = Settings::new(params);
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
        let storage = window.samples.as_slices().0.as_ptr();
        for x in [1.0, 2.0, 3.0] {
            window.push(x, 3, 0);
        }
        assert_eq!(window.sum, 6.0);
        window.push(4.0, 2, 0);
        assert_eq!((window.sum, window.width), (7.0, 2));
        window.push(5.0, 3, u32::MAX);
        assert_eq!((window.sum, window.width), (12.0, 3));
        window.reset();
        assert_eq!(window.samples.as_slices().0.as_ptr(), storage);
        assert_eq!((window.sum, window.width), (0.0, 500));
        let (recent, older) = window.samples.as_slices();
        assert!(older.is_empty());
        assert!(recent.iter().all(|&x| x == 0.));
    }

    #[test]
    fn full_width_retires_old_taps_before_reusing_their_slots() {
        let mut window = Window {
            width: 5000,
            ..Default::default()
        };
        window.push(1., 5000, 0);
        window.push(2., 5000, 0);
        window.push(4., 5000, 0);
        assert_eq!(window.sum, 7.);
        for _ in 3..5000 {
            window.push(0., 5000, 0);
        }
        assert_eq!(window.sum, 7.);
        window.push(8., 5000, 0);
        assert_eq!(window.sum, 14.); // Add 8 and retire 1.
        window.push(16., 4999, 0);
        assert_eq!((window.sum, window.width), (24., 4999)); // Retire 2 and 4.
        window.push(32., 5000, u32::MAX);
        assert_eq!((window.sum, window.width), (56., 5000));
    }
}
