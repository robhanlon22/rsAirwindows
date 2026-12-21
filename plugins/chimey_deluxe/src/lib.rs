//! ChimeyDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, guitar, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<guitar::Voiced<guitar::Fixed<State>>, 10>,
    metadata::METADATA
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

struct Settings {
    gains: [f64; 13],
    drive: f64,
    pad: f64,
    step: f64,
    trim: f64,
}
impl guitar::FixedDepth for State {
    fn reset(&mut self) {
        self.eq.clear();
        self.noise = Default::default();
        self.compressors = Default::default();
    }

    type Settings = Settings;
    fn tune(scale: f64, params: &[f32; 10]) -> Self::Settings {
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
        if drive > 1.0 {
            drive = drive.powf(drive * 2.0);
        }
        let steps = (1.0 / (pad * drive * 0.0005 / scale)).trunc();
        let step = 1.0 / steps;
        let trim = 1.0 - step * (steps / (steps + 1.0));
        Settings {
            gains,
            drive,
            pad,
            step,
            trim,
        }
    }
    fn run(
        &mut self,
        precision: Precision,
        scale: f64,
        targets: [&Self::Settings; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequency = 0.92 / scale + scale * 0.01;
        let tuning = 0.618 + scale * 0.0055;
        self.eq.paired::<false, false, _>(
            &self.noise,
            left,
            right,
            16,
            ([&targets[0].gains, &targets[1].gains], frequency, tuning),
            |stage, lane, mut frame| {
                let Settings {
                    drive, step, trim, ..
                } = *targets[lane];
                for (ch, x) in frame.iter_mut().enumerate() {
                    *x = self.compressors[ch][stage].compress(*x, step, trim, drive);
                }
                frame
            },
        );
        for (lane, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let Settings { drive, pad, .. } = *targets[lane & 1];
            let frame = [*l, *r];
            let output = frame.map(|x| (x / drive * pad).clamp(-1.0, 1.0));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
