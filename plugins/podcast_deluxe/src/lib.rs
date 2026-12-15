//! PodcastDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PodcastDeluxe", "rspodd", &[Parameter::new("Boost", 0.5)]);

struct Stage {
    history: [[f64; 2]; 101],
    cursor: usize,
    gain: [f64; 2],
}
impl Default for Stage {
    fn default() -> Self {
        // The longest delay is 23 samples at 44.1 kHz, 100 at 192 kHz.
        Self {
            history: [[0.0; 2]; 101],
            cursor: 1,
            gain: [2.0; 2],
        }
    }
}
impl Stage {
    fn allpass(&mut self, frame: [f64; 2], delay: usize) -> [f64; 2] {
        const GOLDEN: f64 = 0.6180339887498949;
        let next = self
            .cursor
            .checked_sub(1)
            .filter(|index| *index <= delay)
            .unwrap_or(delay);
        self.history[self.cursor] =
            std::array::from_fn(|i| frame[i] - self.history[next][i] * GOLDEN);
        let output =
            std::array::from_fn(|i| self.history[self.cursor][i] * GOLDEN + self.history[next][i]);
        self.cursor = next;
        output
    }
    fn compress(&mut self, frame: [f64; 2], speed: f64, maximum: f64) -> [f64; 2] {
        std::array::from_fn(|i| {
            let x = frame[i] * self.gain[i];
            let mut trigger = (x.abs() * 4.7).min(4.7).sin();
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            self.gain[i] = (self.gain[i] + trigger.max(-4.2) / speed).min(maximum);
            x
        })
    }
}
// The original output clipper never stores a new previous sample, so
// every overload folds directly to the fixed inner level.
fn fold_peak(x: f64) -> f64 {
    if x.abs() > 0.999 {
        0.56_f64.copysign(x)
    } else {
        x
    }
}

#[derive(Default)]
struct State {
    stages: [Stage; 5],
    noise: noise::Stereo,
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost] = params;
        let overallscale = math::scale(sample_rate);

        let compress = 1.0 + (f64::from(control_boost) * 0.8).powf(2.0);
        let speed1 = 128.0 / compress.powf(2.0) * overallscale;
        let speed2 = speed1 * 1.4;
        let speed3 = speed2 * 1.5;
        let speed4 = speed3 * 1.6;
        let speeds = [speed4 * 1.7, speed4, speed3, speed2, speed1];
        let delays = [23.0, 19.0, 17.0, 13.0, 11.0].map(|n| (n * overallscale) as usize);
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for ((stage, delay), speed) in self.stages.iter_mut().zip(delays).zip(speeds) {
                let shifted = stage.allpass(frame, delay);
                frame = stage.compress(shifted, speed, compress);
            }
            [*l, *r] = self
                .noise
                .output(frame.map(|x| fold_peak(x / compress)), precision);
        }
    }
}
