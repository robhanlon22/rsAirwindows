//! Console8 input, transient shaping and ultrasonic filtering.

use crate::{Kernel, Precision, biquad, clip, noise};
use std::marker::PhantomData;

type Frame = [f64; 2];

/// The full-size inputs differ in resonance, transient response, and
/// whether they decode a signal previously encoded by a console output.
pub trait Tuning {
    const RESONANCE: f64;
    const RESPONSE: Response;
    const DECODE: bool;
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Response {
    Channel,
    Sub,
    Buss,
    Hype,
}

#[derive(Debug)]
pub struct InputPlugin<T> {
    input: Input,
    noise: noise::Stereo,
    tuning: PhantomData<T>,
}

impl<T> Default for InputPlugin<T> {
    fn default() -> Self {
        Self {
            input: Input::default(),
            noise: noise::Stereo::default(),
            tuning: PhantomData,
        }
    }
}

impl<T: Tuning + Send> Kernel<0> for InputPlugin<T> {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.input.prepare(sample_rate, T::RESONANCE);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut frame = self.input.process(input, T::RESPONSE);
            if T::DECODE {
                frame = decode(frame);
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[derive(Debug, Default)]
pub struct Input {
    left: Channel,
    right: Channel,
    high_pass: f64,
    stride: usize,
    filter: Ultrasonic,
}

impl Input {
    pub fn prepare(&mut self, sample_rate: f64, resonance: f64) {
        self.left.flush_denormals();
        self.right.flush_denormals();
        self.high_pass = 12.66 / sample_rate;
        self.filter.prepare(sample_rate, resonance);
        self.stride = stride(sample_rate);
    }

    #[inline]
    pub fn process(&mut self, [l, r]: Frame, response: Response) -> Frame {
        let l = self.left.high_pass(l, self.high_pass);
        let r = self.right.high_pass(r, self.high_pass);
        self.filter.process([
            self.left.curvature.shape(l, self.stride, response),
            self.right.curvature.shape(r, self.stride, response),
        ])
    }
}

pub fn decode(input: Frame) -> Frame {
    input.map(|x| x.clamp(-1.0, 1.0).asin())
}

#[derive(Debug, Default)]
struct Channel {
    low: f64,
    offset: f64,
    curvature: Curvature,
}

impl Channel {
    fn flush_denormals(&mut self) {
        if self.low.abs() < 1.18e-37 {
            self.low = 0.0;
        }
        if self.offset.abs() < 1.18e-37 {
            self.offset = 0.0;
        }
    }

    fn high_pass(&mut self, sample: f64, amount: f64) -> f64 {
        self.low = self.low * (1.0 - amount) + sample * amount;
        // Keep the offset follower a weighted average. A sustained hot
        // input could otherwise drive its feedback coefficient below -1.
        let tracking = (self.low.abs() + 1.0e-5).min(1.0);
        self.offset = self.offset * (1.0 - tracking) + self.low * tracking;
        sample - self.offset
    }
}

pub fn stride(rate: f64) -> usize {
    // The original maps three samples per interval up to four.
    match crate::math::scale(rate) as usize {
        0 | 1 => 4,
        2 => 2,
        _ => 1,
    }
}

#[derive(Debug, Default)]
pub struct Curvature {
    history: [f64; 9],
}

impl Curvature {
    #[inline]
    pub fn shape(&mut self, input: f64, stride: usize, response: Response) -> f64 {
        // Shift only the taps used at this rate. The intervening samples
        // remain in place if a later block switches back to a higher rate.
        match stride {
            1 => self.history.copy_within(0..8, 1),
            2 => {
                for tap in [8, 6, 4, 2] {
                    self.history[tap] = self.history[tap - 2];
                }
            }
            _ => {
                self.history[8] = self.history[4];
                self.history[4] = self.history[0];
            }
        }
        self.history[0] = input;
        let middle = self.history[4];
        let oldest = self.history[8];
        let curvature = input - middle - (middle - oldest);
        let (threshold, weight) = match response {
            Response::Channel => (0.91416342, 0.08583658),
            Response::Sub => (0.73824539, 0.26175461),
            Response::Buss => (0.5685218, 0.4314782),
            Response::Hype => return oldest + clip::sine(curvature) * 0.61803398,
        };
        let softened = if curvature > threshold {
            middle + middle.abs() * (curvature - threshold).sin() * weight
        } else if -curvature > threshold {
            middle - middle.abs() * (-curvature - threshold).sin() * weight
        } else {
            input
        };
        softened.clamp(-clip::SINE_LIMIT, clip::SINE_LIMIT)
    }
}

#[derive(Debug, Default)]
pub struct Ultrasonic {
    enabled: bool,
    lowpass: biquad::Stereo,
}

impl Ultrasonic {
    pub fn prepare(&mut self, sample_rate: f64, resonance: f64) {
        if sample_rate > 49_000.0 {
            self.lowpass
                .retune::<crate::filters::Lowpass>(24_000.0 / sample_rate, resonance);
            self.enabled = true;
        } else if self.enabled {
            *self = Self::default();
        }
    }

    fn process(&mut self, [l, r]: Frame) -> Frame {
        if self.enabled {
            [self.lowpass.left(l), self.lowpass.right(r)]
        } else {
            [l, r]
        }
    }

    /// The fader applies gain on both sides of the first sine and low-pass.
    /// Each output then chooses either another sine or the lookahead clipper.
    pub fn drive(&mut self, input: Frame, gain: f64) -> Frame {
        let driven = input.map(|x| clip::sine(x * gain));
        self.process(driven).map(|x| x * gain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bypass_cannot_suspend_an_ultrasonic_tail() {
        let mut stage = Ultrasonic::default();
        stage.prepare(96_000., 0.75);
        assert!(stage.process([0.5, -0.5])[0] > 0.);
        stage.prepare(48_000., 0.75);
        assert_eq!(stage.process([0.2; 2]), [0.2; 2]);
        stage.prepare(96_000., 0.75);
        assert_eq!(stage.process([0.; 2]), [0.; 2]);
    }

    #[test]
    fn rate_changes_preserve_inactive_taps() {
        let mut input = Input::default();
        input.prepare(132_300.0, 0.5);
        assert_eq!(input.stride, 1);
        for i in 1..=9 {
            input
                .left
                .curvature
                .shape(f64::from(i), input.stride, Response::Channel);
        }
        input.prepare(88_200.0, 0.5);
        input
            .left
            .curvature
            .shape(10.0, input.stride, Response::Channel);
        assert_eq!(
            input.left.curvature.history,
            [10.0, 8.0, 9.0, 6.0, 7.0, 4.0, 5.0, 2.0, 3.0]
        );
        input.prepare(44_100.0, 0.5);
        input
            .left
            .curvature
            .shape(11.0, input.stride, Response::Channel);
        assert_eq!(
            input.left.curvature.history,
            [11.0, 8.0, 9.0, 6.0, 10.0, 4.0, 5.0, 2.0, 7.0]
        );
    }

    #[test]
    fn hype_emphasizes_curvature_while_the_standard_input_softens_peaks() {
        let mut channel = Curvature::default();
        assert_eq!(channel.shape(1.0, 4, Response::Channel), 0.0);
        let mut hype = Curvature::default();
        assert_eq!(
            hype.shape(1.0, 4, Response::Hype),
            1.0_f64.sin() * 0.61803398
        );
    }
}
