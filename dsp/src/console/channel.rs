//! Channel strip models in menu order. Later versions add two desks,
//! a signal-dependent high-pass and a three-sample slew detector.
mod drive_match;
pub use drive_match::{DriveMatch, lowpass_pair};

use super::curve;
use crate::delay::FractionalTap;

/// The high-pass, nonlinear transfer and slew feedback share the desk
/// clock. Preserve the through signal up to the original output trim.
/// Keep pathological overloads out of the parallel high-frequency path.
#[derive(Debug, Default)]
pub struct Through;
impl Through {
    pub fn scaled(input: [f64; 2], gain: f32) -> [f64; 2] {
        input.map(|x| crate::clip::soft_limit(x, 4.) * f64::from(gain))
    }
}
impl crate::resample::Direct<2> for Through {
    fn direct(input: [f64; 2], _: &[f32; 2]) -> [f64; 2] {
        Self::scaled(input, 1.)
    }
}
impl crate::resample::Direct<3> for Through {
    fn direct(input: [f64; 2], p: &[f32; 3]) -> [f64; 2] {
        Self::scaled(input, p[2])
    }
}
/// Fade complete model histories on the design clock. The broadband
/// through path of these desks is independent of the model selection.
pub type Clocked<T, const N: usize> =
    crate::resample::Calibrated<crate::filters::menu::Crossfade<T>, N, Through>;

/// Console5 integrates the negative input difference. The C5Raw
/// control sets centering alone, leaving the through level unchanged.
#[derive(Debug, Default)]
pub struct Inverting;
impl crate::resample::Direct<1> for Inverting {
    fn direct(input: [f64; 2], _: &[f32; 1]) -> [f64; 2] {
        Through::scaled(input, -1.)
    }
}
pub type Raw<T> = crate::resample::Calibrated<T, 1, Inverting>;

/// A calibrated channel with the original 350-sample fader.
pub trait Strip: Default + Send {
    const POLARITY: f64;
    fn process(&mut self, input: [f64; 2]) -> [f64; 2];
}

/// Chase the fader once at the host rate. Applying the unsmoothed
/// target to the full-bandwidth branch would let steps through above
/// the crossover, even with a smoothed gain inside the effect.
#[derive(Debug, Default)]
pub struct Fader<T> {
    channel: T,
    noise: crate::noise::Stereo,
    gain: super::Chase,
    converter: crate::resample::Parallel<f64>,
}

impl<T: Strip> Fader<T> {
    fn through(input: [f64; 2], gain: f64) -> [f64; 2] {
        input.map(|x| crate::clip::soft_limit(x, 4.) * (T::POLARITY * gain))
    }

    fn tick(&mut self, [l, r]: [f64; 2], gain: f64, precision: crate::Precision) -> [f64; 2] {
        let input = self.noise.input(l, r);
        let output = self.channel.process(input.map(|x| x * gain));
        self.noise.output(output, precision)
    }
}

impl<T: Strip> crate::Kernel<1> for Fader<T> {
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            channel: Default::default(),
            noise: Default::default(),
            gain: Default::default(),
            converter: crate::resample::Parallel::prepared(c),
        }
    }
    fn reset(&mut self) {
        self.channel = T::default();
        self.noise = Default::default();
        self.gain = Default::default();
        self.converter.reset();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.gain.set_at(f64::from(params[0]), rate, 44100.);
        self.converter.start_at_zero(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let gain = self.gain.advance();
            let input = [*l, *r];
            if rate == 44100. {
                [*l, *r] = self.tick(input, gain, precision);
                continue;
            }
            if let Some((frame, trim)) =
                self.converter
                    .capture(input, Self::through(input, gain), gain)
            {
                let output = self.tick(frame, trim, crate::Precision::Double);
                let direct = Self::through(frame, trim);
                self.converter
                    .push([output[0] - direct[0], output[1] - direct[1]]);
            }
            let (wet, dry) = self.converter.frame();
            *l = wet[0] + dry[0];
            *r = wet[1] + dry[1];
        }
    }
}

#[derive(Debug)]
pub struct Model {
    pub bass: f64,
    pub slew: f64,
    pub cutoff: f64,
}

impl Model {
    pub fn new(index: usize) -> Self {
        let (bass, slew, cutoff) = match index {
            1 => (0.004096, 0.59969536, 27216.0), // API
            2 => (0.004913, 0.84934656, 23011.0), // SSL
            3 => (0.009216, 0.149, 18544.0),      // Teac
            4 => (0.011449, 0.092, 19748.0),      // Mackie
            _ => (0.005832, 0.33362176, 28811.0), // Neve
        };
        Self { bass, slew, cutoff }
    }
}

pub fn limit(sample: f64, previous: f64, threshold: f64) -> f64 {
    constrain(sample, previous, sample - previous, threshold)
}

fn constrain(sample: f64, previous: f64, delta: f64, limit: f64) -> f64 {
    if delta > limit {
        previous + limit
    } else if delta < -limit {
        previous - limit
    } else {
        sample
    }
}

/// History for native alternating one-poles whose two design periods
/// can span a fractional number of host frames.
#[derive(Debug, Default)]
struct Feedback {
    previous: [f64; 16],
    newest: usize,
}
impl Feedback {
    #[inline]
    fn read(&self, tap: &FractionalTap) -> f64 {
        tap.read(|i| self.previous[(self.newest + i) & 15])
    }
    #[inline]
    fn push(&mut self, value: f64) {
        self.newest = self.newest.wrapping_sub(1) & 15;
        self.previous[self.newest] = value;
    }
}

#[derive(Debug, Default)]
pub struct Bass(Feedback);
impl Bass {
    /// Delay of the preceding update on an alternating lane, measured
    /// from the most recent completed host frame.
    #[inline]
    pub fn process_at(&mut self, tap: FractionalTap, process: impl FnOnce(&mut f64) -> f64) -> f64 {
        let mut state = self.0.read(&tap);
        let output = process(&mut state);
        self.0.push(state);
        output
    }
}

#[derive(Debug, Default, Clone)]
pub struct Slew {
    history: [f64; 3],
    peak: f64,
}
impl Slew {
    pub fn limit(&mut self, x: f64, threshold: f64) -> f64 {
        let [a, b, c] = self.history;
        let delta = (b - c) * 0.381966011250105 - (a - b) * 0.6180339887498949 + (x - a);
        let mut y = constrain(x, a, delta, threshold);
        // An alternating ±0.382T history can sustain ±0.618T forever
        // at zero input. Below T/8, the peak follower proves all four
        // recent inputs were below T/4 (0.875³ > 1/2). The three
        // absolute weights sum to two, so these inputs alone cannot
        // trigger the limiter. Ease out only that residual feedback.
        self.peak = x.abs().max(crate::noise::flush_tiny(self.peak * 0.875));
        if y != x && self.peak < threshold * 0.125 {
            let live = crate::math::smoothstep(self.peak * 8. / threshold);
            let direct = limit(x, a, threshold);
            y = direct + (y - direct) * live;
        }
        self.history = [x * 0.381966011250105 + y * 0.6180339887498949, a, b];
        y
    }
}

pub fn highpass(sample: f64, bass: &mut f64, amount: f64) -> f64 {
    *bass = crate::math::one_pole(*bass, sample, amount);
    sample - *bass
}

pub fn rectifier(x: f64, density: f64) -> f64 {
    let phase = x.abs() * crate::clip::SINE_LIMIT;
    let shaped = if phase > crate::clip::SINE_LIMIT {
        1.0
    } else {
        phase.sin()
    };
    let dry = x * (1.0 - density);
    if x > 0.0 {
        dry + shaped * density
    } else {
        dry - shaped * density
    }
}

pub fn spiral(x: f64) -> f64 {
    curve::spiral(x.clamp(-1.0, 1.0) * 1.2533141373155)
}

#[derive(Debug)]
pub struct Drive {
    density: f64,
    thickness: f64,
}

impl Drive {
    pub fn new(control: f32) -> Self {
        let amount = f64::from(control) * 2.0;
        Self {
            density: amount.min(1.0),
            thickness: (amount - 1.0).max(0.0),
        }
    }

    pub fn track_bass(&self, x: f64, bass: &mut f64, amount: f64) -> f64 {
        let nonlinearity = 5.0 - self.density;
        let scale = (2.0 - (x + nonlinearity) / nonlinearity).abs();
        let feedback = 1.0 - amount * scale;
        // Extreme overload can push this pole below -1. Clear just the
        // affected bank before the runaway bias reaches ChannelX's polynomial.
        *bass = if feedback <= -1.0 {
            0.0
        } else {
            *bass * feedback + x * amount * scale
        };
        *bass
    }

    pub fn saturate(&self, sample: f64) -> f64 {
        self.blend(
            sample,
            spiral(sample),
            (sample.clamp(-1.0, 1.0) * crate::clip::SINE_LIMIT).sin(),
        )
    }

    pub fn blend(&self, dry: f64, distorted: f64, thick: f64) -> f64 {
        if self.density < 1.0 {
            dry * (1.0 - self.density) + distorted * self.density
        } else if self.thickness > 0.0 {
            distorted * (1.0 - self.thickness) + thick * self.thickness
        } else {
            distorted
        }
    }
}

#[derive(Debug, Default)]
pub struct Atmosphere([f64; 13]);
impl Atmosphere {
    pub fn thresholds(rate: f64) -> [f64; 13] {
        let scale = crate::math::scale(rate);
        [
            0.618033988749894,
            0.679837387624884,
            0.747821126387373,
            0.82260323902611,
            0.904863562928721,
            0.995349919221593,
            1.094884911143752,
            1.204373402258128,
            1.32481074248394,
            1.457291816732335,
            1.603020998405568,
            1.763323098246125,
            1.939655408070737,
        ]
        .map(|x| x / scale)
    }

    pub fn constrain(&mut self, dry: f64, mut shaped: f64, thresholds: &[f64; 13]) -> f64 {
        for (&previous, &threshold) in self.0.iter().zip(thresholds) {
            shaped = limit(shaped, previous, threshold);
        }
        // Store the pre-curve signal even when the current frame was limited.
        self.0.rotate_right(1);
        self.0[0] = dry;
        shaped
    }
}
