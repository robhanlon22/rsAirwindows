//! PodcastDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, linked::podcast, math, noise};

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

struct Stage {
    history: [[f64; 2]; 101],
    cursor: usize,
    compressor: podcast::Stage,
}
impl Default for Stage {
    fn default() -> Self {
        // The longest delay is 23 samples at 44.1 kHz, 100 at 192 kHz.
        Self {
            history: [[0.0; 2]; 101],
            cursor: 1,
            compressor: Default::default(),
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
        let speeds = podcast::speeds(128.0 / compress.powf(2.0) * overallscale);
        let delays = [23.0, 19.0, 17.0, 13.0, 11.0].map(|n| (n * overallscale) as usize);
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for ((stage, delay), speed) in self.stages.iter_mut().zip(delays).zip(speeds) {
                let shifted = stage.allpass(frame, delay);
                frame = stage.compressor.process(shifted, speed, compress);
            }
            [*l, *r] = self
                .noise
                .output(frame.map(|x| fold_peak(x / compress)), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overload_releases_to_quiet_audio_without_latching_or_inverting() {
        let mut state = State::default();
        let mut left = vec![4096.0; 4096];
        let mut right = vec![-4096.0; 4096];
        state.render(Precision::Double, 44100.0, &[1.0; 1], &mut left, &mut right);
        left.fill(1e-8);
        right.fill(-1e-8);
        state.render(Precision::Double, 44100.0, &[1.0; 1], &mut left, &mut right);
        assert!(
            left[4095].abs() < 1e-5 && right[4095].abs() < 1e-5,
            "quiet tail still clipped at {}, {}",
            left[4095],
            right[4095]
        );
        left.fill(0.125);
        right.fill(-0.125);
        state.render(Precision::Double, 44100.0, &[1.0; 1], &mut left, &mut right);
        assert!(
            left[4095] > 0.0 && right[4095] < 0.0,
            "unexpected output {}, {}",
            left[4095],
            right[4095]
        );
    }
}
