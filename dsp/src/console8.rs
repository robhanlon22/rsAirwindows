//! Console8 input, transient shaping and ultrasonic filtering.

use crate::{Kernel, Precision, biquad, clip, delay::FractionalTap, noise};
use std::marker::PhantomData;

type Frame = [f64; 2];

// The distributed filter is deliberately absent at 44.1 and 48 kHz.
// Keep the high-rate chain on its existing 96 kHz grid.
const FILTER_THRESHOLD: f64 = 49_000.;

pub type Stage<T, const N: usize> =
    crate::resample::Calibrated<T, N, Distributed, 96000, (), 128, 0>;

#[derive(Debug, Default)]
pub struct Distributed;

impl<const N: usize> crate::resample::Direct<N> for Distributed {
    const ZERO_DRY: bool = true;
    fn use_host_clock(rate: f64) -> bool {
        rate <= FILTER_THRESHOLD
    }
    fn direct(_: Frame, _: &[f32; N]) -> Frame {
        [0.; 2]
    }
}

pub fn latency(rate: f64) -> u32 {
    if rate <= FILTER_THRESHOLD {
        0
    } else {
        crate::resample::latency::<96000>(rate)
    }
}

pub fn buss_latency(rate: f64) -> u32 {
    if rate <= FILTER_THRESHOLD {
        1
    } else {
        crate::resample::aligned_latency::<96000>(rate)
    }
}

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
    stride: [FractionalTap; 2],
    filter: Ultrasonic,
}

impl Input {
    pub fn prepare(&mut self, sample_rate: f64, resonance: f64) {
        self.left.flush_denormals();
        self.right.flush_denormals();
        self.high_pass = 12.66 / sample_rate;
        self.filter.prepare(sample_rate, resonance);
        self.stride = if sample_rate <= FILTER_THRESHOLD {
            // The unfiltered input uses consecutive samples.
            [FractionalTap::new(1.), FractionalTap::new(2.)]
        } else {
            stride(sample_rate)
        };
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
        // Protect the slow offset detector and the curvature delay from
        // out-of-range finite faults. Leave 30 dB above full scale for drive.
        let sample = sample.clamp(-32., 32.);
        self.low = self.low * (1.0 - amount) + sample * amount;
        // Keep the offset follower a weighted average. A sustained hot
        // input could otherwise drive its feedback coefficient below -1.
        let tracking = (self.low.abs() + 1.0e-5).min(1.0);
        self.offset = self.offset * (1.0 - tracking) + self.low * tracking;
        sample - self.offset
    }
}

/// The buss output clips at the end of the chain. Limit any overshoot
/// created when interpolating the already clipped frames.
#[derive(Debug, Default)]
pub struct OutputCeiling;

impl crate::resample::Direct<1> for OutputCeiling {
    fn use_host_clock(rate: f64) -> bool {
        rate <= FILTER_THRESHOLD
    }

    fn direct(_: [f64; 2], _: &[f32; 1]) -> [f64; 2] {
        [0.; 2]
    }

    fn finish(output: [f64; 2]) -> [f64; 2] {
        output.map(clip::ClipOnly2::guard_return)
    }
}

pub fn stride(rate: f64) -> [FractionalTap; 2] {
    // At the 96 kHz operating point the middle tap is two frames old.
    let scale = rate / 48000.;
    [FractionalTap::new(scale), FractionalTap::new(2. * scale)]
}

#[derive(Debug, Default)]
pub struct Curvature {
    history: [f64; 11],
}

impl Curvature {
    #[inline]
    pub fn shape(&mut self, input: f64, stride: [FractionalTap; 2], response: Response) -> f64 {
        self.history.copy_within(..10, 1);
        self.history[0] = input;
        let [middle, oldest] = stride.map(|tap| tap.read(|age| self.history[age]));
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
        if sample_rate > FILTER_THRESHOLD {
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
    fn a_finite_fault_cannot_charge_the_other_channel_or_hold_the_offset() {
        for rate in [44100., 96000., 192000.] {
            let mut struck = Input::default();
            let mut control = Input::default();
            for input in [&mut struck, &mut control] {
                input.prepare(rate, 0.76);
            }
            for frame in 0..(rate as usize + 1024) {
                let hot = if frame < 1024 {
                    f64::from(f32::MAX)
                } else {
                    0.
                };
                let output = struck.process([hot, 0.125], Response::Hype);
                let clean = control.process([0., 0.125], Response::Hype);
                assert_eq!(output[1], clean[1]);
                assert!(output[0].abs() < 64.);
            }
            assert!(struck.process([0.; 2], Response::Hype)[0].abs() < 0.001);
        }
    }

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
    fn rate_changes_read_the_recent_signal_at_the_new_spacing() {
        let mut filter = Curvature::default();
        for (i, rate) in [192000., 44100., 88200., 192000.]
            .into_iter()
            .cycle()
            .take(36)
            .enumerate()
        {
            let y = filter.shape(i as f64, stride(rate), Response::Hype);
            if i >= 10 {
                let age = 2. * rate / 48000.;
                // With a linear ramp the second difference is zero.
                assert!((y - (i as f64 - age)).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn hype_emphasizes_curvature_while_the_standard_input_softens_peaks() {
        let mut channel = Curvature::default();
        assert_eq!(channel.shape(1.0, stride(96000.), Response::Channel), 0.0);
        let mut hype = Curvature::default();
        assert_eq!(
            hype.shape(1.0, stride(96000.), Response::Hype),
            1.0_f64.sin() * 0.61803398
        );
    }
}
