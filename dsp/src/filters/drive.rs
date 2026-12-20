//! Direct-form X and Z cascades keep feedback across brief depth changes.
mod history;
use super::{
    Coefficients, Lowpass,
    classic::Mode,
    direct::{Direct, Silence},
    retune::Tuning,
};
use crate::{Kernel, Precision, clip, math, noise, stages};
use history::{History, Levels};
use std::marker::PhantomData;

pub type Smoothed<T> = crate::ramp::Continuous<T, 4, 0b1111, Cutoff<1>>;

#[derive(Debug, Default)]
pub struct Cutoff<const INDEX: usize, const BIDIRECTIONAL: bool = false> {
    recent: [f64; 3],
    surrounding: f64,
}

impl<const N: usize, const INDEX: usize, const BIDIRECTIONAL: bool> crate::ramp::Retarget<N>
    for Cutoff<INDEX, BIDIRECTIONAL>
{
    fn observe(&mut self, left: &[f64], right: &[f64]) {
        if left.is_empty() {
            return;
        }
        // Distinguish a single impulse just before the edit from a
        // zero crossing in ongoing audio. Keep the two samples before
        // that impulse across arbitrary one-frame callback boundaries.
        self.surrounding = math::peak([self.recent[0], self.recent[1], left[0], right[0]]);
        let count = left.len().min(3);
        self.recent.copy_within(count.., 0);
        for i in 0..count {
            let j = left.len() - count + i;
            self.recent[3 - count + i] = math::peak([left[j], right[j]]);
        }
    }

    fn retarget(&mut self, gains: &mut crate::ramp::Gains<N>, old: &[f32; N], new: &[f32; N]) {
        // On a quiet tail, move to within 1/16 of the requested cutoff.
        // A short upward pulse on a high-Q Holt forecast must also be
        // honored. Averaging it out can strand all poles at the same
        // resonance for the entire release.
        // A slow descent would drain a Holt forecast before the cut
        // or sustain a high-drive X/Z stage after the cut.
        // Projecting the cutoff on live input would splice two
        // responses at the very first sample of a large downward edit.
        if self.surrounding < 1. / 32768. {
            let target = f64::from(new[INDEX]);
            let live = math::smoothstep(self.surrounding * 32768.);
            if old[INDEX] - new[INDEX] > 0.0625 {
                let top = target + 0.0625;
                gains.remap(INDEX, |v| v.min(top) + (v - top).max(0.) * live);
            } else if BIDIRECTIONAL && new[INDEX] - old[INDEX] > 0.0625 {
                let bottom = target - 0.0625;
                gains.remap(INDEX, |v| v.max(bottom) + (v - bottom).min(0.) * live);
            }
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Shape {
    Resonant {
        input: f64,
        drive: f64,
        compensation: f64,
    },
    Limit(f64),
    Notch(f64),
}
// XLowpass clips inside a regenerative loop. Keep the dry signal
// and section input intact, but do not let sub-24-bit residue start an
// oscillator. Full excitation engages immediately, even after silence.
// Its existing 2,048-tick hold and 256-tick release run at 44.1 kHz.
const FLOOR: f64 = 1. / 16_777_216.;

impl Shape {
    fn feedback(&self, active: &mut [f64; 2], input: [f64; 2], silent: [usize; 2]) -> [f64; 2] {
        let Self::Resonant { drive, .. } = *self else {
            return [1.; 2];
        };
        let excess = 1. - 1. / drive;
        std::array::from_fn(|ch| {
            let level = math::smoothstep(input[ch].abs() / FLOOR - 1.);
            if silent[ch] > 0 {
                active[ch] -= 1. / 256.;
            }
            active[ch] = active[ch].max(level);
            1. - (1. - active[ch]) * excess
        })
    }

    fn section(
        &self,
        stage: &mut Direct,
        coefficients: Coefficients,
        frame: [f64; 2],
        first: bool,
        feedback: [f64; 2],
    ) -> [f64; 2] {
        match *self {
            Self::Resonant {
                input,
                drive,
                compensation,
            } => stage.shaped_by_channel(frame.map(|x| x * input), coefficients, |ch, sample| {
                let clipped =
                    noise::flush_tiny(sample * drive).clamp(-clip::SINE_LIMIT, clip::SINE_LIMIT);
                (clipped.sin() * feedback[ch], clipped / compensation)
            }),
            Self::Limit(limit) => stage.shaped(frame, coefficients, |sample| {
                let y = sample.clamp(-limit, limit);
                (y, y)
            }),
            Self::Notch(gain) => {
                let driven = frame.map(|x| clip::sine(if first { x } else { x * gain }));
                let filtered = stage.filter(driven, coefficients);
                stage.bound::<4096>();
                filtered
            }
        }
    }
}

pub trait XTuning: Default + Send {
    const MODE: Mode;

    /// In the resonant low-pass and band-pass, the denormal guard
    /// can excite an audible tone even on an unconnected channel.
    const EXACT_SILENCE: bool = false;

    fn tune(rate: f64, freq: f32, nuke: f32) -> (f64, Shape);
}

// At higher host rates a design tick can span two callbacks. Reuse
// the trigonometry and state projection until tuning or depth changes.
#[derive(Debug)]
struct XSetup {
    controls: (f64, f32, f32),
    shape: Shape,
    mixes: [f64; 4],
    count: usize,
    coeff: Coefficients,
    radius: f64,
}

#[derive(Debug, Default)]
pub struct XFilter<R> {
    setup: Option<XSetup>,
    stages: [Direct; 5],
    depth: stages::Depth<5>,
    silence: Silence,
    excitation: [f64; 2],
    noise: noise::Stereo,
    response: PhantomData<R>,
    history: History,
}

impl<R: XTuning> Kernel<4> for XFilter<R> {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[gain, freq, nuke, wet] = params;
        let gain = (f64::from(gain) + 0.5).powf(4.0);
        let controls = (rate, freq, nuke);
        if self.setup.as_ref().is_some_and(|s| s.controls != controls) {
            self.setup = None;
        }
        let setup = self.setup.get_or_insert_with(|| {
            // Gain, drive and the minimum cutoff are calibrated in cycles
            // per 44.1 kHz sample. Only the filter sees the host interval.
            let (design, shape) = R::tune(44100., freq, nuke);
            let frequency = design / math::scale(rate);
            let mixes = math::stage_mix::<4>(f64::from(nuke));
            let coeff = self.history.prepare(
                Tuning::new(R::MODE, frequency, super::REGION_Q),
                Levels::x(&shape),
                &mut self.stages,
                &mixes,
            );
            XSetup {
                controls,
                shape,
                mixes,
                count: 1 + stages::count(&mixes),
                coeff,
                radius: coeff.pole_radius(),
            }
        });
        let XSetup {
            ref shape,
            mixes,
            count,
            coeff,
            radius,
            ..
        } = *setup;
        let (stages, idle) = self.depth.split(&mut self.stages, count, left.len());
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            let dry = if R::EXACT_SILENCE {
                raw.map(noise::flush_tiny)
            } else if R::MODE == Mode::Notch {
                // A fully driven notch amplifies the usual guard. Exact
                // silence can leave subnormal feedback as the filter decays.
                self.noise.high_gain_input(*l, *r)
            } else {
                self.noise.input(*l, *r)
            };
            let feedback = if R::MODE == Mode::Lowpass {
                let detected = raw.map(|x| if x.abs() < 2. * FLOOR { 0. } else { x });
                let silent = self.silence.advance(detected, idle, |_| radius);
                shape.feedback(&mut self.excitation, raw, silent)
            } else {
                self.silence.advance(raw, idle, |_| radius);
                [1.; 2]
            };
            let mut frame =
                shape.section(&mut stages[0], coeff, dry.map(|x| x * gain), true, feedback);
            for (stage, amount) in stages[1..].iter_mut().zip(mixes) {
                let filtered = shape.section(stage, coeff, frame, false, feedback);
                // Retain both terms at full strength for signed zeros.
                frame = std::array::from_fn(|i| filtered[i] * amount + frame[i] * (1.0 - amount));
            }
            if matches!(shape, Shape::Notch(_)) {
                frame = frame.map(clip::sine);
            }
            [*l, *r] = self
                .noise
                .output(math::mix(dry, frame, f64::from(wet)), precision);
        }
    }
}

pub fn input_gain(input: f64) -> f64 {
    let gain = input * 10.0;
    let squared = gain * gain;
    squared * squared
}

#[derive(Debug)]
pub struct OutputTuning {
    dc_amount: f64,
    gain: f64,
    lowpass: Coefficients,
}

#[derive(Debug, Default)]
pub struct OutputStage {
    tuning: [f64; 2],
    dc: [f64; 2],
    lowpass: Coefficients,
    before: Direct,
    after: Direct,
}

impl OutputStage {
    pub fn prepare(&mut self, rate: f64, (frequency, q): (f64, f64), gain: f64) -> OutputTuning {
        // Z's ultrasonic stages depend only on their design and the clock.
        // Input, output and moving resonance controls leave them untouched.
        let design = [frequency / rate, q];
        if self.tuning != design {
            let next = Coefficients::tune::<Lowpass>(design[0], q);
            if self.lowpass.feedforward[0] != 0. && self.lowpass.feedback != next.feedback {
                self.before.retune(self.lowpass, next, 1.);
                self.after.retune(self.lowpass, next, 1.);
            }
            self.lowpass = next;
            self.tuning = design;
        }
        OutputTuning {
            dc_amount: 0.00069 / math::scale(rate),
            gain,
            lowpass: self.lowpass,
        }
    }

    fn remove_dc(&mut self, frame: [f64; 2], amount: f64) -> [f64; 2] {
        std::array::from_fn(|ch| {
            let dc = &mut self.dc[ch];
            if dc.abs() < 1.18e-37 {
                *dc = 0.0;
            }
            *dc = *dc * (1.0 - amount) + frame[ch] * amount;
            frame[ch] - *dc
        })
    }

    pub fn process(
        &mut self,
        frame: [f64; 2],
        tuning: &OutputTuning,
        curve: impl Fn(f64) -> f64,
    ) -> [f64; 2] {
        let ac = self.remove_dc(frame, tuning.dc_amount);
        let limited = self.before.filter(ac, tuning.lowpass).map(|sample| {
            let x = sample.clamp(-1.0, 1.0);
            curve(x)
        });
        self.after
            .filter(limited, tuning.lowpass)
            .map(|x| x * tuning.gain)
    }
}

pub fn quintic(x: f64) -> f64 {
    x - x * x * x * x * x * 0.1768
}

pub trait ZTuning: Default + Send {
    const MODE: Mode;

    fn saturate(x: f64) -> f64 {
        quintic(x)
    }
    const RESONANCE: f64;
    const OUTPUT_FILTER: (f64, f64) = (15500.0, 0.935);
    const SCALE_FIRST: bool = true;
    fn cutoff_and_clip(rate: f64, freq: f64) -> (f64, f64);
}

#[derive(Debug, Default)]
pub struct ZFilter<R> {
    stages: [Direct; 4],
    depth: stages::Depth<4>,
    output: OutputStage,
    silence: Silence,
    noise: noise::Stereo,
    response: PhantomData<R>,
    history: History,
}
impl<R: ZTuning> Kernel<4> for ZFilter<R> {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, freq, output, poles] = params.map(f64::from);
        let gain = input_gain(input);
        let (design, clip) = R::cutoff_and_clip(44100., freq);
        let frequency = design / math::scale(rate);
        let trim = 0.1 + 3.712 * design;
        let [wet, b, c, d] = math::stage_mix(poles.powf(2.0));
        let additional = [b, c, d];
        let coeff = self.history.prepare(
            Tuning::new(R::MODE, frequency, R::RESONANCE),
            Levels::z(trim, clip),
            &mut self.stages,
            &additional,
        );
        let count = 1 + stages::count(&additional);
        let (stages, idle) = self.depth.split(&mut self.stages, count, left.len());
        let radius = coeff.pole_radius();
        let tuning = self.output.prepare(rate, R::OUTPUT_FILTER, output * 10.0);
        for (l, r) in left.iter_mut().zip(right) {
            self.silence.advance([*l, *r], idle, |_| radius);
            let dry = self.noise.high_gain_input(*l, *r);
            let driven = dry.map(|x| {
                let level = (x * gain).clamp(-1.0, 1.0) * trim;
                if R::SCALE_FIRST { level / clip } else { level }
            });
            let mut frame = stages[0].filter_clipped(driven, coeff);
            for (stage, amount) in stages[1..].iter_mut().zip(additional) {
                let filtered = stage.filter_clipped(frame.map(|x| x / clip), coeff);
                // Retain both terms at full strength for signed zeros.
                frame = std::array::from_fn(|i| filtered[i] * amount + frame[i] * (1.0 - amount));
            }
            let shaped = self
                .output
                .process(frame.map(|x| x / clip), &tuning, R::saturate);
            [*l, *r] = self.noise.output(math::mix(dry, shaped, wet), precision);
        }
    }
}
