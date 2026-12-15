//! ChimeyDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::guitar;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChimeyDeluxe",
    "rscdlx",
    &[
        Parameter::new("Hell", 0.5),
        Parameter::new("Fizz", 0.5),
        Parameter::new("Pick", 0.5),
        Parameter::new("Satan", 0.5),
        Parameter::new("Danger", 0.5),
        Parameter::new("Crtical", 0.5),
        Parameter::new("H Meat", 0.5),
        Parameter::new("L Meat", 0.5),
        Parameter::new("Swing", 0.5),
        Parameter::new("Rarely", 0.5),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    eq: guitar::Stack<12>,
    compressors: [[Envelope; 16]; 2],
}

struct Envelope {
    phase: f64,
    total: f64,
    peaks: [f64; 3],
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            phase: 1.0,
            total: 0.0,
            peaks: [0.0; 3],
        }
    }
}

impl Envelope {
    fn compress(&mut self, x: f64, step: f64, trim: f64, drive: f64) -> f64 {
        self.phase += step;
        self.total += x.abs() * step;
        if self.phase > 1.0 {
            self.phase = 0.0;
            self.peaks = [self.total, self.peaks[0], self.peaks[1]];
            self.total = 0.0;
        }
        let [a, b, c] = self.peaks;
        let z = self.phase * trim;
        let cb = c * (1.0 - z) + b * z;
        let ba = b * (1.0 - z) + a * z;
        let envelope = b + cb * (1.0 - z) + ba * z;
        x * (1.0
            - (envelope * drive * 0.23)
                .clamp(0.0, std::f64::consts::FRAC_PI_2)
                .sin())
    }
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.noise = Default::default();
        self.compressors = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let frequency = 0.92 / scale + scale * 0.01;
        let tuning = 0.618 + scale * 0.0055;
        let mut gains = [1.0; 13];
        let mut drive: f64 = 1.0;
        let mut pad: f64 = 1.0;
        for (gain, &control) in gains[1..11].iter_mut().zip(params) {
            *gain = (f64::from(control) + 1.5) * 0.5;
            drive = drive.max(*gain);
            pad = pad.min(*gain);
        }
        gains[0] = ((1.0 + gains[1]) * 0.5).min(gains[1]);
        gains[11] = gains[10];
        let poles = 16;
        if drive > 1.0 {
            drive = drive.powf(drive * 2.0);
        }
        let steps = (1.0 / (pad * drive * 0.0005 / scale)).trunc();
        let step = 1.0 / steps;
        let trim = 1.0 - step * (steps / (steps + 1.0));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let mut sample = input[i];
                for stage in 0..poles {
                    sample = self
                        .eq
                        .equalize(i, stage, sample, &gains, frequency, tuning);
                    sample = self.compressors[i][stage].compress(sample, step, trim, drive);
                }
                (sample / drive * pad).clamp(-1.0, 1.0)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
