//! Direct-form X and Z cascades keep feedback across brief depth changes.
mod history;
use super::{Coefficients, Lowpass, classic::Mode, limits::Direct, retune::Tuning};
use crate::{Kernel, Precision, clip, math, noise, stages};
use history::{History, Levels};
use std::marker::PhantomData;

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
impl Shape {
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

#[derive(Debug, Default)]
pub struct XFilter<R> {
    stages: [Direct; 5],
    depth: stages::Depth<5>,
    silent_frames: [u16; 2],
    noise: noise::Stereo,
    response: PhantomData<R>,
    history: History,
}

impl<R: XTuning> XFilter<R> {
    // The distortion sits inside the feedback loop. Even with zero input,
    // its drive can keep the biquad alternating at Nyquist indefinitely.
    // Preserve the initial ring-out. On sustained digital silence fade just
    // the excess loop gain over 256 frames, independently for each channel.
    fn feedback(&mut self, dry: [f64; 2], shape: &Shape) -> [f64; 2] {
        let Shape::Resonant { drive, .. } = *shape else {
            return [1.0; 2];
        };
        std::array::from_fn(|ch| {
            let frames = &mut self.silent_frames[ch];
            *frames = if dry[ch] == 0.0 {
                frames.saturating_add(1)
            } else {
                0
            };
            let fade = f64::from(frames.saturating_sub(2048).min(256)) / 256.0;
            1.0 - fade * (1.0 - 1.0 / drive)
        })
    }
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
        let (frequency, shape) = R::tune(rate, freq, nuke);
        let mixes = math::stage_mix::<4>(f64::from(nuke));
        let coeff = self.history.prepare(
            Tuning::new(R::MODE, frequency, super::REGION_Q),
            Levels::x(&shape),
            &mut self.stages,
            &mixes,
        );
        let count = 1 + stages::count(&mixes);
        self.depth
            .advance(count, left.len(), |i| self.stages[i] = Direct::default());
        for (l, r) in left.iter_mut().zip(right) {
            let dry = if R::EXACT_SILENCE {
                [*l, *r].map(noise::flush_tiny)
            } else {
                self.noise.input(*l, *r)
            };
            let feedback = if R::EXACT_SILENCE {
                self.feedback(dry, &shape)
            } else {
                [1.0; 2]
            };
            let mut frame = shape.section(
                &mut self.stages[0],
                coeff,
                dry.map(|x| x * gain),
                true,
                feedback,
            );
            for (stage, amount) in self.stages[1..count].iter_mut().zip(mixes) {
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
    lowpass: Coefficients,
    gain: f64,
}
impl OutputTuning {
    pub fn new(rate: f64, (frequency, q): (f64, f64), gain: f64) -> Self {
        Self {
            dc_amount: 0.00069 / math::scale(rate),
            lowpass: Coefficients::tune::<Lowpass>(frequency / rate, q),
            gain,
        }
    }
}

#[derive(Debug, Default)]
pub struct OutputStage {
    dc: [f64; 2],
    before: Direct,
    after: Direct,
}
impl OutputStage {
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
        settings: &OutputTuning,
        curve: impl Fn(f64) -> f64,
    ) -> [f64; 2] {
        let ac = self.remove_dc(frame, settings.dc_amount);
        let limited = self.before.filter(ac, settings.lowpass).map(|sample| {
            let x = sample.clamp(-1.0, 1.0);
            curve(x)
        });
        self.after
            .filter(limited, settings.lowpass)
            .map(|x| x * settings.gain)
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
        let (frequency, clip) = R::cutoff_and_clip(rate, freq);
        let trim = 0.1 + 3.712 * frequency;
        let [wet, b, c, d] = math::stage_mix(poles.powf(2.0));
        let additional = [b, c, d];
        let coeff = self.history.prepare(
            Tuning::new(R::MODE, frequency, R::RESONANCE),
            Levels::z(trim, clip),
            &mut self.stages,
            &additional,
        );
        let count = 1 + stages::count(&additional);
        let stages = self.depth.active(&mut self.stages, count, left.len());
        let tuning = OutputTuning::new(rate, R::OUTPUT_FILTER, output * 10.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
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
