//! VoiceOfTheStarship · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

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

use airwindows_dsp::noise::{Walk, WalkClock, smoothing_weights};
const ALGORITHMS: [(i32, i32); 17] = [
    (1, 11),
    (2, 23),
    (3, 37),
    (4, 43),
    (5, 59),
    (6, 67),
    (7, 79),
    (11, 113),
    (13, 131),
    (17, 173),
    (19, 191),
    (23, 233),
    (31, 311),
    (53, 541),
    (71, 719),
    (113, 1151),
    (1151, 11517),
];

#[derive(Default)]
struct State {
    clock: WalkClock,
    walks: [Walk; 2],
    lane: usize,
    algorithm: usize,
    noise: noise::Stereo,
}
impl State {
    fn select_algorithm(&mut self, index: usize) -> (i32, i32) {
        if index != self.algorithm {
            // Preserve the walk directions and quadratic clock across changes.
            for walk in &mut self.walks {
                walk.clear();
            }
            self.algorithm = index;
        }
        ALGORITHMS[index]
    }
}
impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let filter = f64::from(params[0]);
        let cutoff = (filter * 0.89 + 0.1).powf(3.0).min(1.0);
        let weights = smoothing_weights(1.0 - filter);
        let (low, shape) = self.select_algorithm((f64::from(params[1]) * 16.9) as usize);
        let trim = f64::from(low).sqrt();
        for (l, r) in left.iter_mut().zip(right) {
            let turn = self.clock.tick(&[170003, 17011, 1709, shape, low]);
            let seeds = [self.noise.left, self.noise.right];
            let frame = std::array::from_fn(|i| {
                let walk = &mut self.walks[i];
                let x = walk.step(seeds[i], turn, cutoff, 1 - self.lane);
                walk.reverse();
                walk.smooth(x, &weights) * 0.1 * (1.0 - cutoff) / trim
            });
            self.lane ^= 1;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
