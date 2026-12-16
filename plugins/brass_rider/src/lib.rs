//! BrassRider · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, delay::History, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Default)]
struct Detector {
    high: [f64; 2],
    slew: [f64; 2],
    previous: f64,
}
impl Detector {
    fn measure(&mut self, mut x: f64) -> f64 {
        for high in &mut self.high {
            *high = *high * 0.5 + x * 0.5;
            x -= *high;
        }
        let mut delta = (x - self.previous).abs() / ((x * x).abs() + 0.2);
        self.previous = x;
        for slew in &mut self.slew {
            *slew = *slew * 0.5 + delta * 0.5;
            delta = (delta - *slew).abs();
        }
        if delta > 3.1415 { 0.0 } else { delta.sin() }
    }
}
// Both stages see the left and right detector readings in succession.
// One delayed reading must remove exactly what it added to the average.
#[derive(Default)]
struct Average<const N: usize> {
    history: History<f64, N>,
    level: f64,
}

impl<const N: usize> Average<N> {
    fn reset(&mut self) {
        self.history.reset();
        self.level = 0.;
    }

    #[inline]
    fn follow(&mut self, x: f64) -> f64 {
        let retired = self.history.push(x);
        self.level += x / N as f64;
        self.level -= retired / N as f64;
        self.level
    }
}

#[derive(Default)]
struct State {
    detectors: [Detector; 2],
    control: Average<13_500>,
    gain_window: Average<16_700>,
    noise: noise::Stereo,
}

impl State {
    fn gain(&mut self, input: [f64; 2], threshold: f64, wet: f64) -> f64 {
        for (detector, x) in self.detectors.iter_mut().zip(input) {
            let slew = detector.measure(x * threshold);
            let response = self.control.follow(slew);
            self.gain_window.follow(response * response * 16.);
        }
        // Wet limits the current output gain, never the rolling sum. A dry
        // passage must not leave a negative balance as old readings retire.
        self.gain_window.level.clamp(0., wet * 8.)
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.detectors = Default::default();
        self.control.reset();
        self.gain_window.reset();
        self.noise = noise::Stereo::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[threshold, mix] = params;
        let threshold = f64::from(threshold * 16.0);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let gain = self.gain(dry, threshold, wet);
            let frame = dry.map(|x| x * (1. - wet) + x * gain * wet * 16.);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
