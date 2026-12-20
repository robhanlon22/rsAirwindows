//! BrassRider · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, linked::Sidechain, noise};

type Smoothed =
    airwindows_dsp::ramp::Continuous<State, 2, 0b10, airwindows_dsp::ramp::AfterQuiet<0b10>>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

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
    clock: Sidechain<1>,
    detectors: [Detector; 2],
    control: Average<13_500>,
    gain_window: Average<16_700>,
    noise: noise::Stereo,
}

impl State {
    fn detect(&mut self, input: [f64; 2], threshold: f64) {
        for (detector, x) in self.detectors.iter_mut().zip(input) {
            let slew = detector.measure(x * threshold);
            let response = self.control.follow(slew);
            self.gain_window.follow(response * response * 16.);
        }
    }
}

impl Kernel<2> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            clock: airwindows_dsp::linked::Sidechain::prepared(c),
            detectors: Default::default(),
            control: Default::default(),
            gain_window: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.clock.reset();
        self.detectors = Default::default();
        self.control.reset();
        self.gain_window.reset();
        self.noise = noise::Stereo::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[threshold, mix] = params;
        let threshold = f64::from(threshold * 16.0);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // Clock only the detector and the two rolling averages.
            // Keep the dry signal and the wet gain limit at host rate.
            if let Some((x, [threshold])) = self.clock.input(dry, rate, [threshold]) {
                self.detect(x, threshold);
            }
            let gain = self.gain_window.level.clamp(0., wet * 8.);
            let frame = dry.map(|x| x * (1. - wet) + x * gain * wet * 16.);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
