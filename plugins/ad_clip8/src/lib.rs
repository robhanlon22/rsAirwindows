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
const FRACTIONS: usize = STEPS - 1;
const MAX_LAG: usize = 40;

#[derive(Clone, Copy, Default)]
struct Frame {
    samples: [f64; 2],
    settings: Settings,
}

/// Fractional delay taps in age order. Each stereo sample fans out to
/// multiple phases without changing the order of any phase's sum.
#[derive(Debug)]
struct Phases([[f64; FRACTIONS]; TAPS]);
impl Default for Phases {
    fn default() -> Self {
        Self([[0.; FRACTIONS]; TAPS])
    }
}
impl Phases {
    fn set(&mut self, phase: usize, row: [f64; TAPS]) {
        for (gains, gain) in self.0.iter_mut().zip(row) {
            gains[phase] = gain;
        }
    }
    #[inline(always)]
    fn group<const WIDTH: usize>(
        &self,
        first: usize,
        history: &[[f64; 2]; TAPS],
    ) -> [[f64; 2]; WIDTH] {
        assert!(first + WIDTH <= FRACTIONS);
        let mut sum = [[0.; 2]; WIDTH];
        for (&[l, r], taps) in history.iter().zip(&self.0) {
            for (j, out) in sum.iter_mut().enumerate() {
                out[0] += l * taps[first + j];
                out[1] += r * taps[first + j];
            }
        }
        sum
    }
    #[inline]
    fn interpolate(&self, history: &[[f64; 2]; TAPS], visits: &mut [[f64; 2]]) {
        let (full, tail) = visits.as_chunks_mut::<8>();
        for (j, sums) in full.iter_mut().enumerate() {
            *sums = self.group(8 * j, history);
        }
        let first = full.len() * 8;
        match tail.len() {
            0 => (),
            1 => tail[0] = self.group::<1>(first, history)[0],
            2 => tail.copy_from_slice(&self.group::<2>(first, history)),
            _ => {
                let start = first.min(FRACTIONS - 8);
                let offset = first - start;
                let last = self.group::<8>(start, history);
                tail.copy_from_slice(&last[offset..offset + tail.len()]);
            }
        }
    }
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
    phases: Box<[Phase]>,
    index: usize,
    audio: [[f64; 2]; TAPS],
    matching: usize,
    queued: [Frame; MAX_LAG],
    write: usize,
}

impl Default for Bank {
    fn default() -> Self {
        Self::with_phases(PHASES)
    }
}

impl Bank {
    fn with_phases(count: usize) -> Self {
        Self {
            phases: vec![Phase::default(); count].into_boxed_slice(),
            index: 0,
            audio: Default::default(),
            matching: TAPS,
            queued: [Frame::default(); MAX_LAG],
            write: 0,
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
    kernels: Phases,
    positions: [(usize, usize); STAGES],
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
        let mut kernels = Phases::default();
        if steps > 1 {
            let omega = std::f64::consts::PI * 2600. / rate;
            let mut products = [1.; TAPS];
            for i in 1..TAPS {
                products[i] = products[i - 1] * (omega * i as f64).sin();
            }
            for k in 1..steps {
                let mut row = [0.; TAPS];
                let t = (HALF - 1) as f64 + k as f64 / steps as f64;
                for (i, c) in row.iter_mut().enumerate() {
                    let sign = if i % 2 == 0 { 1. } else { -1. };
                    *c = sign
                        / (products[i] * products[TAPS - 1 - i] * ((t - i as f64) * omega).sin());
                }
                let gain = row.iter().sum::<f64>();
                kernels.set(k - 1, row.map(|c| c / gain));
            }
        }
        Self {
            phases,
            steps,
            kernels,
            // At stage i the outgoing sample entered i * phases substeps
            // ago. The quotient gives its host age, the remainder selects
            // the substep that delivers the original host sample.
            positions: std::array::from_fn(|i| {
                let ticks = (i + 1) * phases;
                (ticks / steps, ticks % steps)
            }),
            lag: metadata::lag((phases, steps)) as usize,
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Settings {
    // Pack the six-stage depth beside the attenuation flag in the queue.
    depth: u8,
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
        debug_assert!(depth <= STAGES);
        Self {
            depth: depth as u8,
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

type Phase = [Stage; STAGES];

#[derive(Clone, Copy, Default)]
struct Stage {
    clips: [Lookahead; 2],
}

impl Stage {
    fn clip(&mut self, input: [f64; 2], gain: f64) -> [f64; 2] {
        let limited: [f64; 2] =
            std::array::from_fn(|i| limit_slew(input[i] * gain, self.clips[i].previous()));
        std::array::from_fn(|i| self.clips[i].soft_clip(limited[i], SHAPE, Precision::Double))
    }

    // The last stage need only retain its new state except on the
    // phase that returns an exact host sample.
    #[inline]
    fn advance(&mut self, input: [f64; 2], gain: f64) {
        for (clip, x) in self.clips.iter_mut().zip(input) {
            let limited = limit_slew(x * gain, clip.previous());
            clip.advance_soft(limited, SHAPE);
        }
    }

    // A stage leaving the active path resolves its last sample against
    // silence, without applying slew limiting to the silence itself.
    fn finish(&mut self) -> [f64; 2] {
        self.clips
            .each_mut()
            .map(|clip| clip.soft_clip(0., SHAPE, Precision::Double))
    }
}

fn limit_slew(x: f64, previous: f64) -> f64 {
    // A pending sample starts at zero and stays inside ±3. Slew is
    // less than one, so the original ±4 input clamp is redundant.
    // Both soft_clip updates preserve that bound because edge + 4 *
    // softness and sustain + 3 * hardness are below 3, as is the threshold.
    debug_assert!(previous.abs() <= 3.0);
    let change = x - previous;
    if change.abs() > SHAPE.hardness {
        previous + SHAPE.hardness.copysign(change)
    } else {
        x
    }
}

impl Bank {
    fn reset(&mut self) {
        self.phases.fill(Phase::default());
        self.index = 0;
        self.audio.fill([0.; 2]);
        self.matching = TAPS;
        self.queued.fill(Frame::default());
        self.write = 0;
    }

    fn copy_from(&mut self, source: &Self, phases: usize) {
        self.phases[..phases].copy_from_slice(&source.phases[..phases]);
        self.index = source.index;
        self.audio = source.audio;
        self.matching = source.matching;
        self.queued = source.queued;
        self.write = source.write;
    }

    fn process(&mut self, samples: [f64; 2], settings: Settings, setup: &Setup) -> [f64; 2] {
        let previous = self.queued[(self.write + MAX_LAG - 1) % MAX_LAG].settings;
        self.matching = if previous.depth == settings.depth {
            (self.matching + 1).min(MAX_LAG)
        } else {
            1
        };
        self.queued[self.write].settings = settings;
        let center = self.write + MAX_LAG - if setup.steps == 1 { 0 } else { HALF };
        let held = center % MAX_LAG;
        let controls = self.queued[held].settings;
        let steady = self.matching > setup.lag;
        let first = if setup.steps == 1 {
            samples
        } else {
            self.audio.rotate_left(1);
            self.audio[TAPS - 1] = samples;
            self.audio[HALF - 1]
        };
        if controls.depth == 0 {
            self.queued[held].samples = controls.input(first);
        }
        let mut inputs = [[0.; 2]; STEPS];
        let inputs = &mut inputs[..setup.steps];
        inputs[0] = first;
        if setup.steps > 1 && !(steady && controls.depth == 0) {
            if self.matching < TAPS {
                inputs[1..].fill(first);
            } else {
                setup.kernels.interpolate(&self.audio, &mut inputs[1..]);
            }
        }
        if steady && controls.depth == 0 {
            self.index = (self.index + setup.steps) % setup.phases;
        } else if steady && controls.depth == 1 && setup.steps == 1 {
            // One visit through one stage needs neither interpolation
            // nor a gain schedule. Its output is one phase cycle old.
            let frame = first.map(|x| x * SHAPE.threshold);
            self.queued[(center - setup.phases) % MAX_LAG].samples =
                self.phases[self.index][0].clip(frame, controls.gain);
            self.index = (self.index + 1) % setup.phases;
        } else if steady && controls.depth == 1 {
            let (age, exact) = setup.positions[0];
            // No gain queue or intermediate outputs are needed when
            // only one stage runs, including during boost sweeps.
            let mut result = [0.; 2];
            for (step, &sample) in inputs.iter().enumerate() {
                let input = sample.map(|x| x * SHAPE.threshold);
                let stage = &mut self.phases[self.index][0];
                self.index += 1;
                if self.index == setup.phases {
                    self.index = 0;
                }
                if step == exact {
                    result = stage.clip(input, controls.gain);
                } else {
                    stage.advance(input, controls.gain);
                }
            }
            self.queued[(center - age) % MAX_LAG].samples = result;
        } else if steady {
            let depth = usize::from(controls.depth);
            let (age, exact) = setup.positions[depth - 1];
            let mut result = [0.; 2];
            // Stage zero sees the centered frame. Each later stage
            // uses the gain of the preceding stage's output. Its source
            // advances to the next frame at the indicated substep.
            let mut gains = [(controls.gain, controls.gain, 0); STAGES];
            let gains = &mut gains[..depth];
            for (gain, &(delay, crossing)) in gains[1..].iter_mut().zip(&setup.positions) {
                let earlier = self.queued[(center - delay - 1) % MAX_LAG].settings.gain;
                let later = self.queued[(center - delay) % MAX_LAG].settings.gain;
                *gain = (earlier, later, crossing);
            }
            for (step, &input) in inputs.iter().enumerate() {
                let stages = &mut self.phases[self.index];
                self.index += 1;
                if self.index == setup.phases {
                    self.index = 0;
                }
                let mut frame = input.map(|x| x * SHAPE.threshold);
                for (stage, &(earlier, later, crossing)) in stages.iter_mut().zip(gains.iter()) {
                    frame = stage.clip(frame, if step < crossing { earlier } else { later });
                }
                if step == exact {
                    result = frame;
                }
            }
            self.queued[(center - age) % MAX_LAG].samples = result;
        } else {
            for (step, &input) in inputs.iter().enumerate() {
                let stages = &mut self.phases[self.index];
                self.index += 1;
                if self.index == setup.phases {
                    self.index = 0;
                }
                let mut frame = controls.input(input);
                let mut current = controls;
                for (i, (stage, &(age, exact))) in
                    stages.iter_mut().zip(&setup.positions).enumerate()
                {
                    // Before this stage's exact substep, the outgoing
                    // sample came from the preceding host frame.
                    let slot = (center - age - usize::from(step < exact)) % MAX_LAG;
                    let previous = self.queued[slot].settings;
                    if usize::from(current.depth) > i {
                        frame = stage.clip(frame, current.gain);
                    } else if usize::from(previous.depth) > i {
                        frame = stage.finish();
                    }
                    if usize::from(previous.depth) == i + 1 && step == exact {
                        self.queued[slot].samples = frame;
                    }
                    current = previous;
                }
            }
        }
        // Unused stages only delayed completed audio. Keep that delay
        // once per host sample. A full cascade may finish this frame.
        let out = self.queued[(self.write + MAX_LAG - setup.lag) % MAX_LAG];
        self.write = (self.write + 1) % MAX_LAG;
        out.settings.output(out.samples)
    }
}

impl Kernel<3> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        let Some(rate) = c.rate() else {
            return Self::default();
        };
        let setup = Setup::new(rate);
        Self {
            banks: std::array::from_fn(|_| Bank::with_phases(setup.phases)),
            setup,
            rate,
            mode: Default::default(),
            current: None,
            primary: 0,
            drain: 0,
            mix: Default::default(),
            cursor: 0,
            noise: Default::default(),
        }
    }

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

#[test]
fn every_depth_keeps_the_entering_frames_gain_and_latency() {
    for rate in [
        44_100., 44_100.1, 47_952.048, 48_000., 88_200., 96_000., 192_000.,
    ] {
        let setup = Setup::new(rate);
        let mut bank = Bank::with_phases(setup.phases);
        for _ in 0..2 {
            bank.reset();
            let mut due = [[0.; 2]; MAX_LAG];
            for i in 0..1024 {
                // Below both the slew and clipping thresholds the only
                // changes are the gains carried by each individual frame.
                let mode = if i < 512 { i % 8 } else { i / 64 % 8 };
                let settings =
                    Settings::new(1. + (i % 17) as f64 * 0.01, (i % 31) as f32 / 30., mode);
                let x = ((i % 59) as f64 - 29.) * 0.0001;
                let input = [x, -0.7 * x];
                let mut expected = settings.input(input);
                for _ in 0..settings.depth {
                    expected = expected.map(|v| v * settings.gain);
                }
                due[(i + setup.lag) % MAX_LAG] = settings.output(expected);
                assert_eq!(
                    bank.process(input, settings, &setup),
                    due[i % MAX_LAG],
                    "rate {rate}, frame {i}, mode {mode}"
                );
            }
        }
    }
}

#[test]
fn slew_matches_clamped_input_at_the_edges_and_through_overload() {
    fn clamped(x: f64, previous: f64) -> f64 {
        let mut x = x.clamp(-4., 4.);
        if x - previous > SHAPE.hardness {
            x = previous + SHAPE.hardness;
        }
        if x - previous < -SHAPE.hardness {
            x = previous - SHAPE.hardness;
        }
        x
    }

    for previous in [-3., -SHAPE.threshold, -0., 0., SHAPE.threshold, 3.] {
        for edge in [
            -f64::MAX,
            -4.,
            previous - SHAPE.hardness,
            -0.,
            0.,
            previous + SHAPE.hardness,
            4.,
            f64::MAX,
        ] {
            for x in [edge.next_down(), edge, edge.next_up()] {
                assert_eq!(
                    limit_slew(x, previous).to_bits(),
                    clamped(x, previous).to_bits()
                );
            }
        }
    }

    let mut actual = Stage::default();
    let mut original = [Lookahead::default(); 2];
    for gain in [1., 10f64.powf(18. / 20.)] {
        for x in [0.25, 4., -4., f64::MAX, -f64::MAX] {
            for _ in 0..32 {
                let input = [x, -x];
                let expected = std::array::from_fn(|i| {
                    let limited = clamped(input[i] * gain, original[i].previous());
                    original[i].soft_clip(limited, SHAPE, Precision::Double)
                });
                assert_eq!(
                    actual.clip(input, gain).map(f64::to_bits),
                    expected.map(f64::to_bits)
                );
            }
        }
        let flushed = original
            .each_mut()
            .map(|c| c.soft_clip(0., SHAPE, Precision::Double));
        assert_eq!(actual.finish().map(f64::to_bits), flushed.map(f64::to_bits));
    }
}

#[test]
fn independent_phase_sums_keep_tap_order_and_odd_remainders() {
    let input: [[f64; 2]; TAPS] =
        std::array::from_fn(|i| [(i as f64 * 1.71).cos(), 0.13 - i as f64 * 0.19]);
    let rows: [[_; TAPS]; FRACTIONS] = std::array::from_fn(|phase| {
        std::array::from_fn(|i| ((i + phase * 17) as f64 * 0.731).sin())
    });
    for count in 0..=rows.len() {
        let mut out = [[-0.; 2]; FRACTIONS];
        let mut coefficients = Phases::default();
        for (i, row) in rows.iter().enumerate() {
            coefficients.set(i, *row);
        }
        coefficients.interpolate(&input, &mut out[..count]);
        for (i, (row, frame)) in rows.iter().zip(out).enumerate() {
            let reference: [f64; 2] = std::array::from_fn(|ch| {
                if i >= count {
                    return -0.;
                }
                row.iter()
                    .zip(input)
                    .fold(0., |sum, (gain, x)| sum + gain * x[ch])
            });
            assert_eq!(
                frame.map(f64::to_bits),
                reference.map(f64::to_bits),
                "{count} phases, row {i}"
            );
        }
    }
}
