//! VoiceOfTheStarship · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<State, 2, 0b1>;

use airwindows_dsp::noise::{Walk, WalkClock, smoothing_weights};
const ALGORITHMS: [(i32, i32); metadata::ALGORITHM.labels.len()] = [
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
    generator: airwindows_dsp::resample::Generator,
    seeds: noise::Stereo,
    clock: WalkClock,
    walks: [Walk; 2],
    lane: usize,
    algorithm: usize,
    noise: noise::Stereo,
}
impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let filter = f64::from(params[0]);
        let cutoff = (filter * 0.89 + 0.1).powf(3.0).min(1.0);
        let weights = smoothing_weights(1.0 - filter);
        let index = metadata::ALGORITHM.index(params[1]);
        let (low, shape) = ALGORITHMS[index];
        let trim = f64::from(low).sqrt();
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.generator.render(sample_rate, || {
                if self.algorithm != index {
                    // Preserve walk directions and the quadratic clock. A change
                    // between generated samples must not reset the walks twice.
                    for walk in &mut self.walks {
                        walk.clear();
                    }
                    self.algorithm = index;
                }
                let turn = self.clock.tick(&[170003, 17011, 1709, shape, low]);
                let seeds = [self.seeds.left, self.seeds.right];
                self.seeds.advance();
                let frame = std::array::from_fn(|i| {
                    let walk = &mut self.walks[i];
                    let x = walk.step(seeds[i], turn, cutoff, 1 - self.lane);
                    walk.reverse();
                    walk.smooth(x, &weights) * 0.1 * (1.0 - cutoff) / trim
                });
                self.lane ^= 1;
                frame
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
