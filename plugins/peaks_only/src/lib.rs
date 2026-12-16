//! PeaksOnly · Airwindows (MIT)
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

#[derive(Default)]
struct State {
    delays: [Allpass; 4],
    noise: noise::Stereo,
}

struct Allpass {
    frames: Box<[[f64; 2]]>,
    cursor: usize,
}

impl Default for Allpass {
    fn default() -> Self {
        Self {
            frames: vec![[0.0; 2]; 1503].into_boxed_slice(),
            cursor: 1,
        }
    }
}

fn expand(sample: f64) -> f64 {
    sample.clamp(-1.0, 1.0).asin()
}

impl Allpass {
    fn process(&mut self, frame: [f64; 2], limit: usize) -> [f64; 2] {
        let next = if self.cursor == 0 || self.cursor > limit + 1 {
            limit
        } else {
            self.cursor - 1
        };
        let delayed = self.frames[next];
        let current = std::array::from_fn(|i| expand(frame[i]) - delayed[i] * 0.5);
        self.frames[self.cursor] = current;
        self.cursor = next;
        std::array::from_fn(|i| current[i] * 0.5 + delayed[i])
    }
}
impl Kernel<0> for State {
    fn reset(&mut self) {
        for stage in &mut self.delays {
            stage.frames.fill([0.0; 2]);
            stage.cursor = 1;
        }
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let limits = [149.0, 179.0, 191.0, 223.0].map(|x| (x * scale) as usize);
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (stage, limit) in self.delays.iter_mut().zip(limits) {
                frame = stage.process(frame, limit);
            }
            [*l, *r] = self
                .noise
                .output(frame.map(|x| expand(x) * 0.63679), precision);
        }
    }
}
