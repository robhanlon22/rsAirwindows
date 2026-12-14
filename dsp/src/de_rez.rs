//! Shared sample clocks, interpolation and quantization for the DeRez family.

use std::array;

pub(crate) struct Settings {
    rate: f64,
    step: f64,
    soften: f64,
}

impl Settings {
    pub(crate) fn new(rate: f32, resolution: f32, sample_rate: f64) -> Self {
        let rate = (f64::from(rate).powf(3.0) + 0.0005).min(1.0);
        Self {
            rate: rate / crate::math::scale(sample_rate),
            step: (1.0 - f64::from(resolution)).powf(3.0) / 3.0,
            soften: (1.0 + rate) / 2.0,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Reducer {
    previous_input: [f64; 2],
    held: [f64; 2],
    position: f64,
    rate: f64,
    step: f64,
}

impl Reducer {
    pub(crate) fn previous_input(&self) -> [f64; 2] {
        self.previous_input
    }

    pub(crate) fn sample_and_hold(&mut self, input: [f64; 2], target: &Settings) -> [f64; 2] {
        self.rate = (self.rate * 999.0 + target.rate) / 1000.0;
        self.step = (self.step * 999.0 + target.step) / 1000.0;
        self.position += self.rate;
        let previous = std::mem::replace(&mut self.previous_input, input);
        if self.position <= 1.0 {
            return self.held;
        }

        // Interpolate across the clock crossing and soften only that frame.
        self.position -= 1.0;
        let held = self.held;
        self.held =
            array::from_fn(|ch| previous[ch] * self.position + input[ch] * (1.0 - self.position));
        array::from_fn(|ch| held[ch] * (1.0 - target.soften) + self.held[ch] * target.soften)
    }

    pub(crate) fn quantize(&self, frame: [f64; 2]) -> [f64; 2] {
        if self.step <= 0.0005 {
            return frame;
        }
        frame.map(|x| round_away(x, self.step) * (1.0 - self.step))
    }
}

pub(crate) fn round_away(sample: f64, step: f64) -> f64 {
    const MAX_BINS: u32 = 4096;
    let magnitude = sample.abs();
    // Repeated subtraction determines which side of an exact bin boundary
    // a sample lands on. Keep it through at least ±2.048 at every active
    // resolution. Beyond the budget, skip whole bins with one remainder.
    // At extreme levels a direct subtraction can round back to its input.
    let mut offset = if magnitude > step * f64::from(MAX_BINS) {
        magnitude % step
    } else {
        magnitude
    };
    // Accumulated rounding can leave a tiny positive residual after MAX_BINS.
    for _ in 0..=MAX_BINS {
        if offset <= 0.0 {
            break;
        }
        offset -= step;
    }
    (magnitude - offset).copysign(sample)
}

// DeRez4 and DeRez5 bracket their interpolators with two independent
// quadratic filter stages. Bright halves the input only on the first pass.
pub(crate) struct Clock {
    pub(crate) step: f64,
    pub(crate) trim: f64,
}
impl Clock {
    fn from_period(period: f64) -> Self {
        let step = 0.99999999 / period;
        Self {
            step,
            trim: 1.0 - step * (period / (period + 1.0)),
        }
    }
    pub(crate) fn new(rate: f64) -> Self {
        if rate == 0.0 {
            return Self {
                step: 0.0,
                trim: 1.0,
            };
        }
        Self::from_period(if rate > 1e-6 {
            (1.0 / rate).trunc()
        } else {
            999999.0
        })
    }
}

pub(crate) struct Tone {
    bright: Option<Clock>,
    bass: Clock,
}
impl Tone {
    pub(crate) fn new(bright: f32, bass: f32, scale: f64) -> Self {
        let period = (1.0 - f64::from(bright).powf(2.0)) * 4.0 * scale;
        let bright = (period > 1.0).then(|| Clock::from_period(period.trunc()));
        let bass = Clock::new(f64::from(bass).powf(4.0) * 0.25 / scale);
        Self { bright, bass }
    }
}

#[derive(Default)]
struct Quadratic {
    phase: f64,
    sum: f64,
    a: f64,
    b: f64,
    c: f64,
}
impl Quadratic {
    fn filter(&mut self, input: f64, clock: &Clock) -> (f64, f64) {
        self.phase += clock.step;
        self.sum += input * clock.step;
        if self.phase > clock.trim {
            self.c = self.b;
            self.b = self.a;
            self.a = self.sum * (0.5 - clock.step * 0.082);
            self.sum = 0.0;
            self.phase = 0.0;
        }
        let x = self.phase;
        (
            self.b + self.c * (1.0 - x) * (1.0 - x),
            self.b * 2.0 * (1.0 - x) * x + self.a * x * x,
        )
    }
}

#[derive(Default)]
struct Filter {
    bright: Quadratic,
    bass: Quadratic,
}
impl Filter {
    fn process(&mut self, mut x: f64, settings: &Tone, drive: f64) -> f64 {
        if let Some(bright) = &settings.bright {
            let (a, b) = self.bright.filter(x * drive, bright);
            x = (a + b) / bright.trim;
        }
        if settings.bass.step > 0.0 {
            let (a, b) = self.bass.filter(x, &settings.bass);
            x = (x - a * 0.5 - b * 0.5) / settings.bass.trim;
        }
        x
    }
}

#[derive(Default)]
pub(crate) struct Interpolator {
    pre: Filter,
    post: Filter,
    phase: f64,
    previous: f64,
    current: f64,
}
impl Interpolator {
    pub(crate) fn process(
        &mut self,
        x: f64,
        tone: &Tone,
        reduce: impl FnOnce(&mut Self, f64) -> f64,
    ) -> f64 {
        let input = self.pre.process(x, tone, 0.5);
        let reduced = reduce(self, input);
        self.post.process(reduced, tone, 1.0)
    }
    pub(crate) fn advance(&mut self, x: f64, step: f64) -> bool {
        self.phase += step;
        if self.phase <= 0.9999999 {
            return false;
        }
        self.previous = self.current;
        self.current = x;
        self.phase = 0.0;
        true
    }
    pub(crate) fn interpolate(&self, width: f64) -> f64 {
        self.previous + (self.current - self.previous) * (self.phase * width)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantization_preserves_repeated_subtraction_at_bin_boundaries() {
        // Five subtractions of 0.2 leave a tiny positive offset, so the
        // reference takes one more step. Direct division would return 1.0.
        for sign in [-1.0, 1.0] {
            assert_eq!(round_away(sign, 0.2), sign * 1.2);
            assert_eq!(
                round_away(sign * 4.096, 0.001),
                sign * 4.096_999_999_999_702
            );
            assert_eq!(round_away(sign * 512.0625, 0.125), sign * 512.125);
        }
    }

    #[test]
    fn overload_cannot_stall_a_smoothed_quantizer() {
        let mut reducer = Reducer::default();
        let target = Settings::new(1.0, 0.0, 44_100.0);
        let peak = f64::from(f32::MAX);
        let mut output = [0.0; 2];
        for _ in 0..256 {
            let held = reducer.sample_and_hold([peak, -peak], &target);
            output = reducer.quantize(held);
            assert!(output.iter().all(|sample| sample.is_finite()));
        }
        assert!(output[0] > 1.0 && output[1] < -1.0);
        assert_eq!(output[0], -output[1]);
    }
}
