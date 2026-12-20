//! Position and slope filters shared by the consoles and guitar processors.
use crate::{math, ramp, stages::DampedDepth};

/// Retune both feedback delays of the 44.1 kHz filter by the same
/// bilinear transform. Raising a knob to a sample-rate-dependent power
/// changes both the damping and (in the split filters) the pole count.
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    frequency: f64,
    resonance: f64,
    warp: f64,
    slope: [f64; 2],
    position: [f64; 2],
    output: [f64; 2],
}

impl Tuning {
    #[inline]
    pub fn new(frequency: f64, resonance: f64, rate: f64) -> Self {
        Self::with_warp(frequency, resonance, (44100. - rate) / (44100. + rate))
    }

    #[inline]
    fn with_warp(f: f64, resonance: f64, warp: f64) -> Self {
        let a = 1. - f;
        let b = 1. - f * f;
        let feedback = f * resonance;
        let position = 1. - warp * b;
        let determinant = (1. - warp * a) * position + warp * f * b * feedback;
        let inverse = determinant.recip();
        let gain = (1. - warp) * inverse;
        // Solve the two feedback equations once for a unit error and
        // a unit of stored angle. Every stage shares those coefficients.
        let slope = [f * gain, a * position * gain];
        // The position factor cancels from the step numerator. Use a
        // single reciprocal even for signal-dependent AngleFilter poles.
        let step = [
            f * (f * (1. - warp * a) + b * feedback) * inverse,
            b * feedback * a * gain,
        ];
        let correction = slope.map(|s| s * feedback);
        let prediction = |i: usize| warp * step[i] + correction[i];
        Self {
            frequency: f,
            resonance,
            warp,
            slope: [(1. + warp) * slope[0], (1. + warp) * slope[1] - warp],
            position: step.map(|x| (1. + warp) * x),
            output: [a * prediction(0) + f, a * prediction(1)],
        }
    }

    #[inline]
    pub fn apply(self, pole: &mut Pole, input: f64) -> f64 {
        let f = self.frequency;
        if self.warp == 0. {
            return pole.resonant(input, f, self.resonance);
        }
        // The state is normalized by 1-q to preserve a constant signal.
        let error = input - pole.position;
        let old = pole.angle;
        let dot = |[x, y]: [f64; 2]| x * error + y * old;
        let predicted = pole.position + dot(self.output);
        pole.angle = dot(self.slope);
        pole.position += dot(self.position);
        predicted
    }

    #[inline]
    // Near zero the double-rate exponent pushes even the 1% control
    // below 1 Hz. Release trapped offsets up to a coefficient of 0.001.
    fn console_cut(self, pole: &mut Pole, input: f64) -> f64 {
        pole.release_near_dc(self.frequency * 0.02);
        self.apply(pole, input)
    }

    #[inline]
    fn cut(self, pole: &mut Pole, input: f64) -> f64 {
        pole.release_near_dc(self.frequency);
        self.apply(pole, input)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Pole {
    position: f64,
    angle: f64,
}

impl Pole {
    /// Keep the second position update, which uses the newly filtered sample.
    #[inline]
    pub fn filter(&mut self, input: f64, frequency: f64) -> f64 {
        self.resonant(input, frequency, 1.0)
    }

    /// AngleFilter scales the predicted slope after advancing its integrator.
    #[inline]
    pub fn resonant(&mut self, input: f64, frequency: f64, resonance: f64) -> f64 {
        self.angle = self.angle * (1.0 - frequency) + (input - self.position) * frequency;
        let prediction = (self.position + self.angle * frequency * resonance) * (1.0 - frequency);
        let output = prediction + input * frequency;
        self.position = prediction + output * frequency;
        output
    }

    /// Damp position and slope together as the cutoff closes.
    /// Either value can restart the filter transient when it reopens.
    #[inline]
    pub fn release_near_dc(&mut self, frequency: f64) {
        self.position = math::release_near_dc(self.position, frequency);
        self.angle = math::release_near_dc(self.angle, frequency);
    }

    /// Scale position and angle together so a dormant pole keeps its phase.
    pub fn attenuate(&mut self, gain: f64) {
        self.position = crate::noise::flush_tiny(self.position * gain);
        self.angle = crate::noise::flush_tiny(self.angle * gain);
    }

    #[inline]
    fn release(&mut self) -> f64 {
        self.angle = math::release(self.angle);
        self.position = math::release(self.position);
        self.position
    }
}

/// Console strips run at their design rate. Both exponents refer to
/// the original 44.1 kHz normalization in the parameter mapping.
pub(crate) fn cutoffs(lowpass: f64, highpass: f64, scale: f64) -> [f64; 2] {
    [lowpass.max(0.002).powf(scale), highpass.powf(scale + 2.)]
}

#[derive(Debug)]
struct Cut<const N: usize> {
    poles: [[Pole; 2]; N],
    cutoff: ramp::Switched<1>,
}

impl<const N: usize> Default for Cut<N> {
    fn default() -> Self {
        Self {
            poles: [[Pole::default(); 2]; N],
            cutoff: Default::default(),
        }
    }
}

impl<const N: usize> Cut<N> {
    #[inline]
    fn process(
        &mut self,
        dry: [f64; 2],
        target: f64,
        highpass: bool,
        rate: f64,
        warp: f64,
        console: Option<f64>,
    ) -> [f64; 2] {
        let active = if highpass { target > 0. } else { target < 1. };
        let audible = self.cutoff.audible();
        let step = if let Some(mix) = console {
            // Follow the cutoff to the endpoint through the outgoing
            // fade. Freezing one frame earlier depends on host rounding.
            self.cutoff.weighted(Some([target]), mix, rate)
        } else {
            self.cutoff.advance(active.then_some([target]), rate)
        };
        let Some(([frequency], wet)) = step else {
            if audible {
                self.poles.fill([Pole::default(); 2]);
            }
            return dry;
        };
        let tuning = Tuning::with_warp(frequency, 1., warp);
        let mut low = dry;
        let mut residual = dry;
        for [left, right] in &mut self.poles {
            if console.is_some() {
                low[0] = tuning.console_cut(left, low[0]);
                low[1] = tuning.console_cut(right, low[1]);
            } else {
                low[0] = tuning.cut(left, low[0]);
                low[1] = tuning.cut(right, low[1]);
            }
            if highpass {
                residual[0] -= low[0] * (1. / N as f64);
                residual[1] -= low[1] * (1. / N as f64);
            }
        }
        math::mix(dry, if highpass { residual } else { low }, wet)
    }
}

/// The fixed stereo cascade shared by Cabs2, ConsoleH and ConsoleX2.
#[derive(Debug, Default)]
pub struct StereoCuts {
    high: Cut<21>,
    low: Cut<13>,
}

impl StereoCuts {
    pub fn process(&mut self, frame: [f64; 2], cutoffs: [f64; 2]) -> [f64; 2] {
        self.process_at(frame, cutoffs, 44100.)
    }

    #[inline]
    pub fn process_at(&mut self, frame: [f64; 2], [low, high]: [f64; 2], rate: f64) -> [f64; 2] {
        let warp = (44100. - rate) / (44100. + rate);
        let frame = self.high.process(frame, high, true, rate, warp, None);
        self.low.process(frame, low, false, rate, warp, None)
    }

    pub(crate) fn console(
        &mut self,
        frame: [f64; 2],
        [low, high]: [f64; 2],
        mix: [f64; 2],
        rate: f64,
    ) -> [f64; 2] {
        let frame = self.high.process(frame, high, true, rate, 0., Some(mix[1]));
        self.low.process(frame, low, false, rate, 0., Some(mix[0]))
    }
}

// One 10-bit increment on a 32-stage control. Join the two responses
// only in that small neighborhood of each integer. At the integer
// itself the original pole count is exact, including both endpoints.
fn stage_fraction(distance: f64) -> f64 {
    let t = (distance * 32.).min(1.);
    t * t * (3. - 2. * t)
}

/// A loop whose limit is a fractional depth runs one extra pole as
/// soon as that limit exceeds an integer.
pub fn ceiling_depth(depth: f64) -> f64 {
    let whole = depth.floor();
    whole + stage_fraction(depth - whole)
}

/// The two ConsoleX3 filter banks have independent depth controls.
#[derive(Debug, Default)]
pub(crate) struct VariableCut {
    poles: [Pole; 28],
    depth: DampedDepth<28, 1>,
    requested: f64,
    selection: crate::stages::Selection<28>,
    active: bool,
}
impl VariableCut {
    pub(crate) fn prepare(&mut self, depth: f64, frames: usize, quiet: usize) {
        // ConsoleX3 casts its depth to an integer before looping,
        // so the transition is immediately *below* each integer.
        let whole = depth.ceil();
        self.requested = whole - stage_fraction(whole - depth);
        self.depth.prepare(
            &mut self.poles,
            self.requested.ceil() as usize,
            frames,
            [quiet],
            |pole, _, gain| {
                pole.attenuate(gain);
            },
        );
    }

    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    fn bypass(&mut self) {
        if self.active {
            // The cutoff can move back into range in this block.
            // Keep the depth selected at the block boundary.
            self.poles.fill(Pole::default());
            self.selection = Default::default();
            self.active = false;
        }
    }

    #[inline]
    pub(crate) fn highpass(&mut self, mut sample: f64, frequency: f64, rate: f64) -> f64 {
        if frequency <= 0.0 {
            self.bypass();
            return sample;
        }
        self.active = true;
        let count = self.selection.fractional(self.requested, rate);
        let weight = 1. / self.selection.total();
        let mut low = sample;
        let tuning = Tuning::with_warp(frequency, 1., 0.);
        for (i, pole) in self.poles[..count].iter_mut().enumerate() {
            low = tuning.console_cut(pole, low);
            sample -= low * weight * self.selection.through(i);
        }
        sample
    }

    #[inline]
    pub(crate) fn lowpass(&mut self, mut sample: f64, frequency: f64, rate: f64) -> f64 {
        if frequency >= 1.0 {
            self.bypass();
            return sample;
        }
        self.active = true;
        let count = self.selection.fractional(self.requested, rate);
        let tuning = Tuning::with_warp(frequency, 1., 0.);
        if self.selection.settled() {
            for pole in &mut self.poles[..count] {
                sample = tuning.console_cut(pole, sample);
            }
            return sample;
        }
        let mut output = 0.;
        for (i, pole) in self.poles[..count].iter_mut().enumerate() {
            sample = tuning.console_cut(pole, sample);
            output += sample * self.selection.weight(i + 1);
        }
        output
    }
}

/// A variable-depth split used in AngleEQ and the guitar speaker sections.
#[derive(Debug)]
pub struct Bank {
    poles: [Pole; 35],
    depth: DampedDepth<35, 1>,
    selection: crate::stages::Selection<35>,
    rate: f64,
    frequency: f64,
    sweep: crate::ramp::Control,
    weight: f64,
    requested: f64,
    normalization: crate::ramp::Control,
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            poles: [Pole::default(); 35],
            selection: Default::default(),
            rate: 44100.,
            frequency: 0.,
            sweep: Default::default(),
            weight: 0.,
            requested: 0.,
            normalization: Default::default(),
            depth: DampedDepth::default(),
        }
    }
}

impl Bank {
    /// Load the cutoff target for this block. The fractional depth
    /// sets the mix even when the cascade needs one more whole pole.
    /// Pass the channel's [`crate::stages::SilentFrames::count_block`]
    /// result as `quiet`, shared by banks processing that same input.
    pub fn prepare(&mut self, frequency: f64, frames: usize, quiet: usize) {
        self.prepare_at(frequency, frames, quiet, 44100.);
    }

    pub fn prepare_at(&mut self, frequency: f64, frames: usize, quiet: usize, rate: f64) {
        self.rate = rate;
        let depth = 3.0 + frequency * 32.0;
        self.frequency = frequency;
        self.weight = 1.0 / depth;
        self.requested = ceiling_depth(depth);
        let count = (self.requested.ceil() as usize).min(self.poles.len());
        self.depth
            .prepare(&mut self.poles, count, frames, [quiet], |pole, _, gain| {
                pole.attenuate(gain);
            });
    }

    /// Return the high-pass residual and the last low-pass output.
    /// Call [`Self::prepare`] once before processing a block.
    #[inline]
    pub fn split(&mut self, mut sample: f64) -> (f64, f64) {
        let frequency = self.sweep.at_rate(self.frequency, self.rate);
        let mut high = sample;
        let tuning = Tuning::new(frequency, 1., self.rate);
        let count = self.selection.fractional(self.requested, self.rate);
        // Keep the residual normalized even on a jump from 3 to 35
        // poles, or a reversal with several partly audible taps.
        let strength = self.requested * self.weight;
        let level = self.normalization.at_rate(strength, self.rate);
        let weight = if level == strength && self.selection.settled() {
            self.weight
        } else {
            level / self.selection.total().max(1.)
        };
        // With no depth change every stage has unit weight and only
        // the last output is audible. Keep the quiet path below for gates.
        if self.selection.settled() && frequency >= math::NEAR_DC && sample != 0. {
            for pole in &mut self.poles[..count] {
                sample = tuning.apply(pole, sample);
                high -= sample * weight;
            }
            return (high, sample);
        }
        let mut low = 0.;
        for (i, pole) in self.poles[..count].iter_mut().enumerate() {
            sample = if 1. - frequency == 1. {
                pole.release()
            } else if sample == 0. && pole.position.abs() < 1.18e-37 && pole.angle.abs() < 1.18e-37
            {
                // A closed guitar gate sends exact zeros. Retire each pole
                // before recursive updates enter the subnormal range.
                *pole = Pole::default();
                0.
            } else {
                tuning.cut(pole, sample)
            };
            high -= sample * weight * self.selection.through(i);
            low += sample * self.selection.weight(i + 1);
        }
        (high, low)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepared_coefficients_match_the_simultaneous_position_and_angle_update() {
        for rate in [44_101., 48_000., 96_000., 192_000.] {
            let q = (44100. - rate) / (44100. + rate);
            for f in [0., 1e-5, 0.125, 0.83, 1., 1.5] {
                for resonance in [0., 0.7, 1.] {
                    let mut pole = Pole {
                        position: -0.25,
                        angle: 0.5,
                    };
                    let sample = 0.375;
                    let a = 1. - f;
                    let b = 1. - f * f;
                    let d = 1. - q * b;
                    let det = (1. - q * a) * d + q * f * b * f * resonance;
                    let error = sample - pole.position;
                    let slope = (a * d * pole.angle + f * error) * (1. - q) / det;
                    let drive = slope * f * resonance;
                    let step = (f * f * error + b * drive) / d;
                    let predicted = pole.position + q * step + drive;
                    let value = Tuning::new(f, resonance, rate).apply(&mut pole, sample);
                    assert!((value - (predicted * a + sample * f)).abs() < 1e-12);
                    assert!((pole.position - (-0.25 + (1. + q) * step)).abs() < 1e-12);
                    assert!((pole.angle - (0.5 + (1. + q) * (slope - 0.5))).abs() < 1e-12);
                }
            }
        }
    }

    #[test]
    fn ordinary_cutoffs_follow_the_original_position_and_angle() {
        let mut plain = Pole::default();
        let mut cut = Pole::default();
        for frequency in [0.8, 0.00002, 0.001, 0.1, 1.0] {
            for i in 0..512 {
                let sample = (0.11 * f64::from(i)).sin();
                assert_eq!(
                    plain.filter(sample, frequency),
                    Tuning::new(frequency, 1., 44100.).cut(&mut cut, sample)
                );
            }
        }
    }

    #[test]
    fn near_closed_cutoffs_release_both_coordinates_without_a_step() {
        let mut previous = 0.0;
        for i in 0..=128 {
            let amount = f64::from(i) * (0.00002 / 128.0);
            let value = math::release_near_dc(1., amount);
            assert!((previous..=1.).contains(&value));
            previous = value;
        }
        assert_eq!(previous, 1.);
        let mut pole = Pole {
            position: 1.0,
            angle: -0.25,
        };
        assert!((0.99..1.).contains(&Tuning::new(1e-12, 1., 44100.).cut(&mut pole, 0.)));
        for _ in 0..10_000 {
            Tuning::new(1e-12, 1., 44100.).cut(&mut pole, 0.);
        }
        assert_eq!(pole.position, 0.);
        assert_eq!(pole.angle, 0.);
        assert_eq!(Tuning::new(0.5, 1., 44100.).cut(&mut pole, 0.), 0.);
    }

    #[test]
    fn variable_cut_keeps_a_briefly_idle_stage_until_the_timeout() {
        for idle in [1, 2047, 2048] {
            let mut filter = VariableCut::default();
            filter.prepare(2., 1, 0);
            filter.lowpass(0.25, 0.5, 96_000.);
            filter.prepare(1., idle, 0);
            for _ in 0..idle {
                filter.lowpass(0., 0.5, 96_000.);
            }
            filter.prepare(2., 1, 0);
            let stage = &filter.poles[1];
            assert_eq!(stage.position == 0., idle == 2048);
            assert_eq!(stage.angle == 0., idle == 2048);
        }
    }
}
