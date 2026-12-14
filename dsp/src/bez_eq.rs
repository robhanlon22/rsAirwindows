//! Three four-band passes. BezEQ3 scales the interpolation phase.
//! BezEQ4 shortens the cycle instead and trims the reconstructed signal.
use crate::{noise, Precision};

pub(crate) struct Crossover {
    increment: f64,
    end: f64,
    phase_scale: f64,
    level: f64,
}

fn steps(speed: f64) -> f64 {
    if speed > 1e-6 {
        (1.0 / speed).floor()
    } else {
        999999.0
    }
}

impl Crossover {
    pub(crate) fn scaled_phase(speed: f64) -> Self {
        let count = steps(speed);
        let increment = 1.0 / count;
        Self {
            increment,
            end: 1.0,
            phase_scale: 1.0 - increment * (count / (count + 1.0)),
            level: 1.0,
        }
    }
    pub(crate) fn short_cycle(speed: f64, level: f64) -> Self {
        let count = steps(speed);
        let increment = 0.99999999 / count;
        Self {
            increment,
            end: 1.0 - increment * (count / (count + 1.0)),
            phase_scale: 1.0,
            level,
        }
    }
}

#[derive(Default)]
struct Lowpass {
    phase: f64,
    sum: [f64; 2],
    points: [[f64; 2]; 3],
}

impl Lowpass {
    fn update(&mut self, frame: [f64; 2], tuning: &Crossover) -> [f64; 2] {
        self.phase += tuning.increment;
        for (sum, input) in self.sum.iter_mut().zip(frame) {
            *sum += input * tuning.increment;
        }
        if self.phase > tuning.end {
            self.points.rotate_left(1);
            self.points[2] = self
                .sum
                .map(|sample| sample * (0.5 - tuning.increment * 0.082));
            self.sum = [0.0; 2];
            self.phase = 0.0;
        }
        let x = self.phase * tuning.phase_scale;
        let [old, middle, new] = self.points;
        std::array::from_fn(|i| {
            let mut value = middle[i] + old[i] * (1.0 - x) * (1.0 - x);
            value += middle[i] * 2.0 * (1.0 - x) * x + new[i] * x * x;
            value * tuning.level
        })
    }
}

#[derive(Default)]
pub(crate) struct Equalizer {
    passes: [[Lowpass; 3]; 3],
    noise: noise::Stereo,
}

impl Equalizer {
    pub(crate) fn process(
        &mut self,
        precision: Precision,
        crossovers: [Crossover; 3],
        gains: [f64; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for pass in &mut self.passes {
                let mut sum = [0.0; 2];
                for i in 0..3 {
                    let low = pass[i].update(frame, &crossovers[i]);
                    for ch in 0..2 {
                        sum[ch] += (frame[ch] - low[ch]) * gains[i];
                    }
                    frame = low;
                }
                frame = std::array::from_fn(|ch| sum[ch] + frame[ch] * gains[3]);
            }
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}

/// BezEQ samples each crossover directly. BezEQ2 accumulates a whole
/// interval before committing the next point. Both use de Casteljau
/// interpolation, including the middle point in the final blend.
pub(crate) struct Interpolator {
    phase: f64,
    sum: [f64; 2],
    points: [[f64; 2]; 3],
}
impl Default for Interpolator {
    fn default() -> Self {
        // The first input must commit a point immediately.
        Self {
            phase: 1.0,
            sum: [0.0; 2],
            points: [[0.0; 2]; 3],
        }
    }
}
impl Interpolator {
    pub(crate) fn sample<const ACCUMULATE: bool>(
        &mut self,
        input: [f64; 2],
        step: f64,
        trim: f64,
    ) -> [f64; 2] {
        self.phase += step;
        if ACCUMULATE {
            for (sum, x) in self.sum.iter_mut().zip(input) {
                *sum += x * step;
            }
        }
        if self.phase > 1.0 {
            self.phase = 0.0;
            self.points.rotate_left(1);
            self.points[2] = if ACCUMULATE {
                std::mem::take(&mut self.sum)
            } else {
                input
            };
        }
        let t = self.phase * trim;
        let scale = if ACCUMULATE { 0.25 } else { 0.5 };
        let [old, mid, new] = self.points;
        std::array::from_fn(|i| {
            let a = old[i] * (1.0 - t) + mid[i] * t;
            let b = mid[i] * (1.0 - t) + new[i] * t;
            (mid[i] + a * (1.0 - t) + b * t) * scale
        })
    }
}
