//! ADClip8 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{Curve, Lookahead, clock::PHASES},
    math, noise,
    ramp::Crossfade,
};
use metadata::{HALF, MODES, STAGES, STEPS};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3, 0b11>, metadata::METADATA);

const SHAPE: Curve = Curve {
    threshold: 1.618033988749894,
    edge: 1.0,
    sustain: 0.618033988749894,
    hardness: 0.618033988749894,
    softness: 0.381966011250105,
};

const TAPS: usize = 2 * HALF;
const MAX_LAG: usize = 40;

#[derive(Clone, Copy, Default)]
struct Frame {
    samples: [f64; 2],
    settings: Settings,
}

#[derive(Default)]
struct State {
    banks: [Bank; 2],
    setup: Setup,
    rate: f64,
    mode: Crossfade<usize>,
    current: Option<usize>,
    primary: usize,
    drain: usize,
    mix: Mix,
    cursor: usize,
    noise: noise::Stereo,
}

struct Bank {
    phases: Box<[[Stage; STAGES]]>,
    history: [Frame; TAPS],
    index: usize,
    pending: [f64; 2],
    stable: usize,
}
impl Default for Bank {
    fn default() -> Self {
        Self {
            phases: vec![[Stage::default(); STAGES]; PHASES].into_boxed_slice(),
            history: Default::default(),
            index: 0,
            pending: [0.; 2],
            stable: 0,
        }
    }
}
struct Mix([f64; MAX_LAG]);
impl Default for Mix {
    fn default() -> Self {
        Self([0.; MAX_LAG])
    }
}
struct Setup {
    lag: usize,
    phases: usize,
    steps: usize,
    kernels: [[f64; TAPS]; STEPS],
}
impl Default for Setup {
    fn default() -> Self {
        Self::new(44100.)
    }
}
impl Setup {
    fn new(rate: f64) -> Self {
        let (phases, steps) = metadata::spacing(rate);
        // Match 1.3, 3.9, ... 19.5 kHz with the existing centered
        // window. Normalize at DC. The original polynomial fit lost
        // too much upper octave drive before the nonlinear cascade.
        let mut kernels = [[0.; TAPS]; STEPS];
        if steps > 1 {
            let omega = std::f64::consts::PI * 2600. / rate;
            let mut products = [1.; TAPS];
            for i in 1..TAPS {
                products[i] = products[i - 1] * (omega * i as f64).sin();
            }
            for (k, row) in kernels.iter_mut().enumerate().take(steps).skip(1) {
                let t = (HALF - 1) as f64 + k as f64 / steps as f64;
                for (i, c) in row.iter_mut().enumerate() {
                    let sign = if i % 2 == 0 { 1. } else { -1. };
                    *c = sign
                        / (products[i] * products[TAPS - 1 - i] * ((t - i as f64) * omega).sin());
                }
                let gain = row.iter().sum::<f64>();
                for c in row {
                    *c /= gain;
                }
            }
        }
        Self {
            phases,
            steps,
            kernels,
            lag: metadata::lag((phases, steps)) as usize,
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq)]
struct Settings {
    depth: usize,
    gain: f64,
    ceiling: f64,
    attenuate: bool,
}

impl Settings {
    fn new(boost: f64, ceiling: f32, mode: usize) -> Self {
        let depth = if mode == 2 {
            0
        } else {
            mode.saturating_sub(1).max(1)
        };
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

#[derive(Clone, Copy, Default)]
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

impl Bank {
    fn reset(&mut self) {
        self.phases.fill([Stage::default(); STAGES]);
        self.history.fill(Frame::default());
        self.index = 0;
        self.pending = [0.; 2];
        self.stable = 0;
    }

    fn copy_from(&mut self, source: &Self, phases: usize) {
        self.phases[..phases].copy_from_slice(&source.phases[..phases]);
        self.history = source.history;
        self.index = source.index;
        self.pending = source.pending;
        self.stable = source.stable;
    }

    fn process(&mut self, samples: [f64; 2], settings: Settings, setup: &Setup) -> [f64; 2] {
        let Setup {
            phases,
            steps,
            kernels,
            ..
        } = setup;
        let (phases, steps) = (*phases, *steps);
        // Read the substep whose six-stage latency lands on the original
        // host sample. Round the reporting delay up only if it needs a carry.
        let receive = (phases * STAGES) % steps;
        let center = if steps == 1 { TAPS - 1 } else { HALF - 1 };

        let last = self.history[center].settings;
        self.history.rotate_left(1);
        self.history[TAPS - 1] = Frame { samples, settings };
        let held = self.history[center];
        if held.settings != last {
            self.stable = 0;
        }
        // Do not interpolate a clipping monitor transient into a
        // different depth, even during single-frame mode changes.
        let interpolate = steps > 1
            && self
                .history
                .iter()
                .all(|f| f.settings.depth == held.settings.depth);
        let mut result = [0.; 2];
        for (step, kernel) in kernels.iter().enumerate().take(steps) {
            let mut input = held.samples;
            if step > 0 && interpolate {
                input = [0.; 2];
                for (c, f) in kernel.iter().zip(&self.history) {
                    input[0] += c * f.samples[0];
                    input[1] += c * f.samples[1];
                }
            }
            let mut controls = held.settings;
            let mut frame = controls.input(input);
            let stages = &mut self.phases[self.index];
            if self.stable < STAGES * phases {
                self.stable += 1;
                for (index, stage) in stages.iter_mut().enumerate() {
                    frame = stage.transition(index, frame, &mut controls);
                }
            } else {
                // Every in-flight stage now carries these controls.
                let (active, delays) = stages.split_at_mut(controls.depth);
                for stage in active {
                    frame = stage.clip(frame, controls.gain);
                }
                for stage in delays {
                    frame = std::mem::replace(&mut stage.delay, frame);
                }
            }
            self.index = if self.index + 1 == phases {
                0
            } else {
                self.index + 1
            };
            if step == receive {
                result = controls.output(frame);
            }
        }
        if receive != 0 {
            result = std::mem::replace(&mut self.pending, result);
        }
        result
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        for bank in &mut self.banks {
            bank.reset();
        }
        self.primary = 0;
        self.current = None;
        self.mode = Crossfade::default();
        self.drain = 0;
        self.mix.0.fill(0.);
        self.cursor = 0;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if self.rate != sample_rate {
            self.reset();
            self.setup = Setup::new(sample_rate);
            self.rate = sample_rate;
        }
        let lag = self.setup.lag;
        let [boost, ceiling, mode] = *params;
        let boost = 10.0_f64.powf(f64::from(boost) * 18.0 / 20.0);
        let mode = MODES.index(mode);
        for (l, r) in left.iter_mut().zip(right) {
            let samples = self.noise.high_gain_input(*l, *r);
            let (a, b, mix) = self.mode.advance(mode, sample_rate);
            if self.current.replace(a).is_some_and(|last| last != a) {
                self.primary ^= 1;
            }
            // Attach the blend to the frame entering the cascade.
            // A completed fade can still have old frames in flight.
            let amount = if self.primary == 0 { mix } else { 1. - mix };
            let delayed = std::mem::replace(&mut self.mix.0[self.cursor], amount);
            self.cursor = (self.cursor + 1) % lag;
            let [one, two] = &mut self.banks;
            let (main, other) = if self.primary == 0 {
                (one, two)
            } else {
                (two, one)
            };
            if a != b {
                if self.drain == 0 {
                    other.copy_from(main, self.setup.phases);
                }
                self.drain = lag;
            }
            let mut output = main.process(samples, Settings::new(boost, ceiling, a), &self.setup);
            if self.drain > 0 {
                let second = other.process(samples, Settings::new(boost, ceiling, b), &self.setup);
                let weight = if self.primary == 0 {
                    delayed
                } else {
                    1. - delayed
                };
                output = math::mix(output, second, weight);
                if a == b {
                    self.drain -= 1;
                }
            }
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
