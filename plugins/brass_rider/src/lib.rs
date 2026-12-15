//! BrassRider · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BrassRider",
    "rsbrsr",
    &[
        Parameter::new("Thresh", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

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
const SPAN: usize = 40000;
struct Average {
    history: Box<[f64]>,
    level: f64,
}
impl Default for Average {
    fn default() -> Self {
        Self {
            history: vec![0.0; SPAN * 2 + 1].into_boxed_slice(),
            level: 0.0,
        }
    }
}
impl Average {
    fn reset(&mut self) {
        self.history.fill(0.0);
        self.level = 0.0;
    }
    fn follow(&mut self, x: f64, cursor: usize, delay: usize) -> f64 {
        self.history[cursor] = x;
        self.history[cursor + SPAN] = x;
        self.level += x / (delay + 1) as f64;
        self.level -= self.history[cursor + delay] / delay as f64;
        self.level
    }
}
#[derive(Default)]
struct State {
    detectors: [Detector; 2],
    control: Average,
    level: Average,
    cursor: usize,
    noise: noise::Stereo,
}
impl Kernel<2> for State {
    fn reset(&mut self) {
        self.detectors = Default::default();
        self.control.reset();
        self.level.reset();
        self.cursor = 0;
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresh, control_dry_wet] = params;
        let limit_out: f64 = f64::from(control_thresh * 16.0f32);

        let wet = f64::from(control_dry_wet);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // Both detection passes feed the same two rolling windows in L/R order.
            for (detector, x) in self.detectors.iter_mut().zip(dry) {
                let slew = detector.measure(x * limit_out);
                let gain = self.control.follow(slew, self.cursor, 13500);
                let level = self.level.follow(gain * gain * 16.0, self.cursor, 16700);
                self.level.level = level.min(wet * 8.0);
                self.cursor = self.cursor.checked_sub(1).unwrap_or(SPAN);
            }
            let frame = dry.map(|x| x * (1.0 - wet) + x * self.level.level * wet * 16.0);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
