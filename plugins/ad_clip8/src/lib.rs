//! ADClip8 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{Curve, Lookahead},
    noise,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const SHAPE: Curve = Curve {
    threshold: 1.618033988749894,
    edge: 1.0,
    sustain: 0.618033988749894,
    hardness: 0.618033988749894,
    softness: 0.381966011250105,
};

#[derive(Default)]
struct State {
    stages: [Stage; metadata::METADATA.latency as usize],
    noise: noise::Stereo,
}

#[derive(Clone, Copy, Default)]
struct Settings {
    depth: usize,
    gain: f64,
    ceiling: f64,
    attenuate: bool,
}

impl Settings {
    fn new([boost, ceiling, mode]: [f32; 3]) -> Self {
        let mode = MODES.index(mode);
        let depth = if mode == 2 {
            0
        } else {
            mode.saturating_sub(1).max(1)
        };
        let boost = 10.0_f64.powf(f64::from(boost) * 18.0 / 20.0);
        Self {
            depth,
            gain: (boost - 1.0) / depth.max(1) as f64 + 1.0,
            ceiling: (1.0 + f64::from(ceiling) * 0.23594733) * 0.5,
            attenuate: mode == 1,
        }
    }

    fn input(self, dry: [f64; 2]) -> [f64; 2] {
        dry.map(|x| {
            let x = x * SHAPE.threshold;
            if self.depth == 0 {
                // Clips monitors the excess at the input to the first stage.
                ((x * self.gain).abs() - SHAPE.threshold).max(0.0)
            } else {
                x
            }
        })
    }

    fn output(self, samples: [f64; 2]) -> [f64; 2] {
        samples.map(|x| {
            let x = if self.attenuate { x / self.gain } else { x };
            x * self.ceiling
        })
    }
}

#[derive(Default)]
struct Stage {
    clips: [Lookahead; 2],
    delay: [f64; 2],
    pending: Settings,
}

impl Stage {
    fn clip(&mut self, input: [f64; 2], gain: f64) -> [f64; 2] {
        std::array::from_fn(|i| {
            let clip = &mut self.clips[i];
            let limited = limit_slew(input[i] * gain, clip.previous());
            clip.soft_clip(limited, SHAPE, Precision::Double)
        })
    }

    // On a change of depth the frame entering this stage and the one
    // leaving it can take different paths. Both still advance by one slot.
    fn transition(&mut self, index: usize, samples: [f64; 2], settings: &mut Settings) -> [f64; 2] {
        std::mem::swap(&mut self.pending, settings);
        let was_active = index < settings.depth;
        if index < self.pending.depth {
            let clipped = self.clip(samples, self.pending.gain);
            if was_active { clipped } else { self.delay }
        } else {
            let delayed = std::mem::replace(&mut self.delay, samples);
            if was_active {
                // Finish the last clip against silence and clear both flags.
                self.clips
                    .each_mut()
                    .map(|clip| clip.soft_clip(0.0, SHAPE, Precision::Double))
            } else {
                delayed
            }
        }
    }
}

fn limit_slew(x: f64, previous: f64) -> f64 {
    let mut x = x.clamp(-4.0, 4.0);
    if x - previous > SHAPE.hardness {
        x = previous + SHAPE.hardness;
    }
    if x - previous < -SHAPE.hardness {
        x = previous - SHAPE.hardness;
    }
    x
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(*params);
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let mut frame = settings.input(self.noise.input(*l, *r));
            let mut controls = settings;
            if i < self.stages.len() {
                for (index, stage) in self.stages.iter_mut().enumerate() {
                    frame = stage.transition(index, frame, &mut controls);
                }
            } else {
                // All six pending frames now have the current controls.
                let (active, delays) = self.stages.split_at_mut(settings.depth);
                for stage in active {
                    frame = stage.clip(frame, settings.gain);
                }
                for stage in delays {
                    frame = std::mem::replace(&mut stage.delay, frame);
                }
            }
            [*l, *r] = self.noise.output(controls.output(frame), precision);
        }
    }
}
