//! BezEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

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

use airwindows_dsp::bez_eq::Interpolator;

struct Timing {
    step: f64,
    trim: f64,
    delay: usize,
}
impl Timing {
    fn new(frequency: f64) -> Self {
        let period = (1.0 / frequency.clamp(1e-5, 1.0)).floor().min(4096.0);
        let step = 1.0 / period;
        let trim = 1.0 - step * (period / (period + 1.0));
        Self {
            step,
            trim,
            delay: (period * 0.5 * trim) as usize,
        }
    }
}

struct Crossover {
    filter: Interpolator,
    frames: Box<[[f64; 2]]>,
    cursor: usize,
}

impl Default for Crossover {
    fn default() -> Self {
        Self {
            filter: Default::default(),
            frames: vec![[0.0; 2]; 2049].into_boxed_slice(),
            cursor: 1,
        }
    }
}
impl Crossover {
    fn clear(&mut self) {
        self.filter = Default::default();
        self.frames.fill([0.0; 2]);
        self.cursor = 1;
    }

    fn lowpass(&mut self, frame: [f64; 2], timing: &Timing) -> [f64; 2] {
        self.filter.sample::<true>(frame, timing.step, timing.trim)
    }

    fn align(&mut self, frame: [f64; 2], timing: &Timing) -> [f64; 2] {
        self.frames[self.cursor] = frame;
        self.cursor += 1;
        if self.cursor > timing.delay {
            self.cursor = 0;
        }
        self.frames[self.cursor]
    }
}

#[derive(Default)]
struct State {
    upper: Crossover,
    lower: Crossover,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.upper.clear();
        self.lower.clear();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, upper, mid, lower, bass] = params.map(f64::from);
        let [treble, mid, bass] = [treble, mid, bass].map(|gain| gain * 2.0);
        let scale = math::scale(rate);
        let upper = Timing::new(upper / scale);
        let lower = Timing::new(lower.powf(2.0) / scale);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut middle = self.upper.lowpass(input, &upper);
            let delayed = self.upper.align(input, &upper);
            let low = self.lower.lowpass(middle, &lower);
            if mid > 0.0001 {
                for i in 0..2 {
                    middle[i] += (delayed[i] - middle[i]) * (treble / mid);
                }
            }
            let aligned = self.lower.align(middle, &lower);
            let frame = std::array::from_fn(|i| low[i] * bass + (aligned[i] - low[i]) * mid);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
