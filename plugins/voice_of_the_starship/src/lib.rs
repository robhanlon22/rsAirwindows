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
    lane: usize,
    algorithm: airwindows_dsp::ramp::Crossfade<usize>,
    voices: [Voice; 2],
    noise: noise::Stereo,
}

#[derive(Default, Clone)]
struct Voice {
    clock: WalkClock,
    walks: [Walk; 2],
    algorithm: usize,
}

impl Kernel<2> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            generator: airwindows_dsp::resample::Generator::prepared(c),
            seeds: Default::default(),
            lane: Default::default(),
            algorithm: Default::default(),
            voices: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.generator.reset();
        self.seeds = Default::default();
        self.lane = 0;
        self.algorithm = Default::default();
        self.voices = Default::default();
        self.noise = Default::default();
    }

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
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.generator.render(sample_rate, || {
                // The walk runs on its 44.1 kHz clock. The old and new
                // algorithms consume the same draw, even during a reversal.
                let seeds = [self.seeds.left, self.seeds.right];
                self.seeds.advance();
                let lane = 1 - self.lane;
                self.lane ^= 1;
                self.algorithm
                    .render_with(index, 44100., &mut self.voices, |choice, voice| {
                        if voice.algorithm != choice {
                            // Preserve the direction and the quadratic clock.
                            for walk in &mut voice.walks {
                                walk.clear();
                            }
                            voice.algorithm = choice;
                        }
                        let (low, shape) = ALGORITHMS[choice];
                        let trim = f64::from(low).sqrt();
                        let turn = voice.clock.tick(&[170003, 17011, 1709, shape, low]);
                        std::array::from_fn(|i| {
                            let walk = &mut voice.walks[i];
                            let x = walk.step(seeds[i], turn, cutoff, lane);
                            walk.reverse();
                            walk.smooth(x, &weights) * 0.1 * (1.0 - cutoff) / trim
                        })
                    })
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
