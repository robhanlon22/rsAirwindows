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

// The console extends the release up to a cutoff coefficient of 0.001.
// It depends only on the old state, so release the active span before
// filtering to test the cutoff once per cascade.
#[inline]
fn release_console(poles: &mut [Pole], frequency: f64) {
    let coefficient = frequency * 0.02;
    if coefficient >= math::NEAR_DC {
        return;
    }
    for pole in poles {
        pole.release_near_dc(coefficient);
    }
}

impl<const N: usize> Cut<N> {
    #[inline]
    fn process<const CONSOLE: bool>(
        &mut self,
        dry: [f64; 2],
        target: f64,
        highpass: bool,
        rate: f64,
        warp: f64,
        mix: f64,
    ) -> [f64; 2] {
        let audible = self.cutoff.audible();
        // Follow the cutoff to the endpoint through the outgoing
        // fade. Freezing one frame earlier depends on host rounding.
        let step = self.cutoff.weighted(Some([target]), mix, rate);
        self.apply::<CONSOLE>(dry, highpass, warp, audible, step)
    }

    #[inline]
    fn apply<const CONSOLE: bool>(
        &mut self,
        dry: [f64; 2],
        highpass: bool,
        warp: f64,
        audible: bool,
        step: Option<([f64; 1], f64)>,
    ) -> [f64; 2] {
        let Some(([frequency], wet)) = step else {
            if audible {
                self.poles.fill([Pole::default(); 2]);
            }
            return dry;
        };
        let tuning = Tuning::with_warp(frequency, 1., warp);
        if CONSOLE {
            release_console(self.poles.as_flattened_mut(), frequency);
        }
        let mut low = dry;
        let mut residual = dry;
        for [left, right] in &mut self.poles {
            if CONSOLE {
                low[0] = left.filter(low[0], frequency);
                low[1] = right.filter(low[1], frequency);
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

    // Traverse the bank once. Each pole consumes every tick in chronological
    // order. Bypass and near-DC release can retire state between ticks, so
    // retain the scalar path whenever either transition is possible.
    #[inline]
    fn group<const HIGH: bool, const B: usize>(
        &mut self,
        dry: [[f64; 2]; B],
        targets: [f64; B],
        rate: f64,
        mix: [f64; B],
    ) -> [[f64; 2]; B] {
        let mut audible = self.cutoff.audible();
        let steps: [_; B] =
            std::array::from_fn(|i| self.cutoff.weighted(Some([targets[i]]), mix[i], rate));
        if steps
            .iter()
            .all(|x| matches!(x,Some(([f],_)) if *f * 0.02 >= math::NEAR_DC))
        {
            let params = steps.map(Option::unwrap_or_default);
            let mut low = dry;
            let mut residual = dry;
            for [left, right] in &mut self.poles {
                for i in 0..B {
                    let ([f], _) = params[i];
                    low[i][0] = left.filter(low[i][0], f);
                    low[i][1] = right.filter(low[i][1], f);
                    if HIGH {
                        for ch in 0..2 {
                            residual[i][ch] -= low[i][ch] * (1. / N as f64);
                        }
                    }
                }
            }
            let wet = if HIGH { residual } else { low };
            return std::array::from_fn(|i| math::mix(dry[i], wet[i], params[i].1));
        }
        std::array::from_fn(|i| {
            let y = self.apply::<true>(dry[i], HIGH, 0., audible, steps[i]);
            audible = steps[i].is_some();
            y
        })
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
        self.weighted(
            frame,
            [low, high],
            [f64::from(low < 1.), f64::from(high > 0.)],
            rate,
        )
    }

    /// Use the same audible range as the cabinet's direct path.
    pub fn weighted(
        &mut self,
        frame: [f64; 2],
        [low, high]: [f64; 2],
        mix: [f64; 2],
        rate: f64,
    ) -> [f64; 2] {
        let warp = (44100. - rate) / (44100. + rate);
        let frame = self
            .high
            .process::<false>(frame, high, true, rate, warp, mix[1]);
        self.low
            .process::<false>(frame, low, false, rate, warp, mix[0])
    }

    pub(crate) fn group<const B: usize>(
        &mut self,
        dry: [[f64; 2]; B],
        cutoffs: [[f64; 2]; B],
        mix: [[f64; 2]; B],
        rate: f64,
    ) -> [[f64; 2]; B] {
        let frame = self
            .high
            .group::<true, B>(dry, cutoffs.map(|f| f[1]), rate, mix.map(|x| x[1]));
        self.low
            .group::<false, B>(frame, cutoffs.map(|f| f[0]), rate, mix.map(|x| x[0]))
    }

    pub(crate) fn console(
        &mut self,
        frame: [f64; 2],
        [low, high]: [f64; 2],
        mix: [f64; 2],
        rate: f64,
    ) -> [f64; 2] {
        let frame = self
            .high
            .process::<true>(frame, high, true, rate, 0., mix[1]);
        self.low
            .process::<true>(frame, low, false, rate, 0., mix[0])
    }
}

#[derive(Debug, Clone, Copy)]
struct Stage<const C: usize>([Pole; C]);

impl<const C: usize> Default for Stage<C> {
    fn default() -> Self {
        Self([Pole::default(); C])
    }
}

impl<const C: usize> Stage<C> {
    #[inline]
    fn filter(&mut self, input: [f64; C], frequency: f64) -> [f64; C] {
        std::array::from_fn(|ch| self.0[ch].filter(input[ch], frequency))
    }
}

/// ConsoleX3 has one selected depth per cut. Both sides see the same
/// cutoff, transition and tick rate. Quiet history is channel-specific.
#[derive(Debug)]
pub(crate) struct VariableCut<const C: usize> {
    poles: [Stage<C>; 28],
    depth: DampedDepth<28, C>,
    requested: f64,
    selection: crate::stages::Selection<28>,
    active: bool,
}

impl<const C: usize> Default for VariableCut<C> {
    fn default() -> Self {
        Self {
            poles: [Stage::default(); 28],
            depth: Default::default(),
            requested: 0.,
            selection: Default::default(),
            active: false,
        }
    }
}

impl<const C: usize> VariableCut<C> {
    pub(crate) fn prepare(&mut self, depth: f64, frames: usize, quiet: [usize; C]) {
        // ConsoleX3 casts its depth to an integer before looping,
        // so the transition is immediately *below* each integer.
        self.requested = crate::stages::floor_depth(depth);
        self.depth.prepare(
            &mut self.poles,
            self.requested.ceil() as usize,
            frames,
            quiet,
            |stage, ch, gain| stage.0[ch].attenuate(gain),
        );
    }
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }
    fn bypass(&mut self) {
        if self.active {
            // The cutoff can move back into range in this block.
            // Keep the depth selected at the block boundary.
            self.poles.fill(Stage::default());
            self.selection = Default::default();
            self.active = false;
        }
    }

    #[inline]
    fn advance(&mut self, frequency: f64, rate: f64) -> usize {
        self.active = true;
        let count = self.selection.fractional(self.requested, rate);
        let coefficient = frequency * 0.02;
        if coefficient < math::NEAR_DC {
            for stage in &mut self.poles[..count] {
                for pole in &mut stage.0 {
                    pole.release_near_dc(coefficient);
                }
            }
        }
        count
    }

    // Work across adjacent ticks so a long cascade has independent samples
    // in flight. Never move an update across a bypass or near-DC release.
    pub(crate) fn group<const HIGH: bool, const B: usize>(
        &mut self,
        input: [[f64; C]; B],
        frequency: [f64; B],
        rate: f64,
    ) -> [[f64; C]; B] {
        if B == 1
            || frequency
                .iter()
                .any(|&f| f * 0.02 < math::NEAR_DC || (!HIGH && f >= 1.))
        {
            return std::array::from_fn(|i| {
                if HIGH {
                    self.highpass(input[i], frequency[i], rate)
                } else {
                    self.lowpass(input[i], frequency[i], rate)
                }
            });
        }
        let mut low = input;
        let mut output = if HIGH { input } else { [[0.; C]; B] };
        if self.selection.holds(self.requested) {
            let count = self.requested as usize;
            let scale = 1. / self.requested;
            for stage in &mut self.poles[..count] {
                for i in 0..B {
                    low[i] = stage.filter(low[i], frequency[i]);
                    if HIGH {
                        for ch in 0..C {
                            output[i][ch] -= low[i][ch] * scale;
                        }
                    }
                }
            }
            return if HIGH { output } else { low };
        }
        self.active = true;
        // A rising or falling depth can move between ticks. Advance
        // each crossfade exactly once, then process any unshared tail.
        let mut weights = [[0.; 28]; B];
        let mut scale = [0.; B];
        let mut settled = [false; B];
        let counts: [usize; B] = std::array::from_fn(|i| {
            let count = self.selection.fractional(self.requested, rate);
            scale[i] = 1. / self.selection.total();
            settled[i] = self.selection.settled();
            for (j, w) in weights[i][..count].iter_mut().enumerate() {
                *w = if HIGH {
                    self.selection.through(j)
                } else {
                    self.selection.weight(j + 1)
                };
            }
            count
        });
        let prefix = counts.into_iter().min().unwrap_or(0);
        let mut apply = |stage: &mut Stage<C>, i: usize, j: usize| {
            low[i] = stage.filter(low[i], frequency[i]);
            for ch in 0..C {
                if HIGH {
                    output[i][ch] -= low[i][ch] * scale[i] * weights[i][j];
                } else {
                    output[i][ch] += low[i][ch] * weights[i][j];
                }
            }
        };
        for (j, stage) in self.poles[..prefix].iter_mut().enumerate() {
            for i in 0..B {
                apply(stage, i, j);
            }
        }
        for (i, count) in counts.into_iter().enumerate() {
            for (j, stage) in self.poles[..count].iter_mut().enumerate().skip(prefix) {
                apply(stage, i, j);
            }
        }
        std::array::from_fn(|i| {
            if !HIGH && settled[i] {
                low[i]
            } else {
                output[i]
            }
        })
    }
    #[inline]
    pub(crate) fn highpass(&mut self, mut input: [f64; C], frequency: f64, rate: f64) -> [f64; C] {
        if frequency <= 0. {
            self.bypass();
            return input;
        }
        let count = self.advance(frequency, rate);
        let weight = 1. / self.selection.total();
        let mut low = input;
        for (i, stage) in self.poles[..count].iter_mut().enumerate() {
            let through = self.selection.through(i);
            low = stage.filter(low, frequency);
            for ch in 0..C {
                input[ch] -= low[ch] * weight * through;
            }
        }
        input
    }

    #[inline]
    pub(crate) fn lowpass(&mut self, mut input: [f64; C], frequency: f64, rate: f64) -> [f64; C] {
        if frequency >= 1. {
            self.bypass();
            return input;
        }
        let count = self.advance(frequency, rate);
        if self.selection.settled() {
            for stage in &mut self.poles[..count] {
                input = stage.filter(input, frequency);
            }
            return input;
        }
        let mut output = [0.; C];
        for (i, stage) in self.poles[..count].iter_mut().enumerate() {
            let weight = self.selection.weight(i + 1);
            input = stage.filter(input, frequency);
            for ch in 0..C {
                output[ch] += input[ch] * weight;
            }
        }
        output
    }
}

/// A variable-depth split used in AngleEQ and the guitar speaker sections.
#[derive(Debug)]
pub struct Bank<const C: usize = 1> {
    poles: [[Pole; C]; 35],
    depth: DampedDepth<35, C>,
    selection: crate::stages::Selection<35>,
    rate: f64,
    frequency: f64,
    sweep: crate::ramp::Control,
    weight: f64,
    requested: f64,
    normalization: crate::ramp::Control,
}

impl<const C: usize> Default for Bank<C> {
    fn default() -> Self {
        Self {
            poles: [[Pole::default(); C]; 35],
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
        self.prepare_channels(frequency, frames, [quiet], rate);
    }

    #[inline]
    pub fn split(&mut self, sample: f64) -> (f64, f64) {
        let ([high], [low]) = self.split_channels([sample]);
        (high, low)
    }
}

impl<const C: usize> Bank<C>
where
    [Pole; C]: Default,
{
    /// Adjacent lanes share the cutoff, normalization and depth clock.
    /// Each lane retains its quiet count and all position and slope histories.
    pub fn prepare_channels(
        &mut self,
        frequency: f64,
        frames: usize,
        quiet: [usize; C],
        rate: f64,
    ) {
        self.rate = rate;
        let depth = 3.0 + frequency * 32.0;
        self.frequency = frequency;
        self.weight = 1.0 / depth;
        self.requested = crate::stages::ceiling_depth(depth);
        let count = (self.requested.ceil() as usize).min(self.poles.len());
        self.depth.prepare(
            &mut self.poles,
            count,
            frames,
            quiet,
            |poles, channel, gain| {
                poles[channel].attenuate(gain);
            },
        );
    }

    /// Return the high-pass residual and the last low-pass output.
    /// Call [`Self::prepare_channels`] once before processing a block.
    #[inline]
    pub fn split_channels(&mut self, mut sample: [f64; C]) -> ([f64; C], [f64; C]) {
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
        let steady = self.selection.settled() && frequency >= math::NEAR_DC;
        let direct = sample.map(|s| steady && s != 0.);
        if direct.iter().all(|&active| active) {
            for poles in &mut self.poles[..count] {
                for ch in 0..C {
                    sample[ch] = tuning.apply(&mut poles[ch], sample[ch]);
                    high[ch] -= sample[ch] * weight;
                }
            }
            return (high, sample);
        }
        let mut low = [0.; C];
        for (i, poles) in self.poles[..count].iter_mut().enumerate() {
            let through = self.selection.through(i);
            let tap = self.selection.weight(i + 1);
            for ch in 0..C {
                let pole = &mut poles[ch];
                let x = sample[ch];
                sample[ch] = if direct[ch] {
                    tuning.apply(pole, x)
                } else if 1. - frequency == 1. {
                    pole.release()
                } else if x == 0. && pole.position.abs() < 1.18e-37 && pole.angle.abs() < 1.18e-37 {
                    // Retire each idle pole before it enters the subnormal range.
                    *pole = Pole::default();
                    0.
                } else {
                    tuning.cut(pole, x)
                };
                high[ch] -= sample[ch] * weight * through;
                low[ch] += sample[ch] * tap;
            }
        }
        // A live lane in a settled bank returns the last pole directly,
        // even if its neighbor took the zero-input path.
        (
            high,
            std::array::from_fn(|ch| if direct[ch] { sample[ch] } else { low[ch] }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stereo_splits_preserve_independent_gated_histories() {
        let mut paired = Bank::<2>::default();
        let mut separate = [Bank::default(), Bank::default()];
        for rate in [44_100., 96_000., 48_000.] {
            for (frequency, len, quiet) in [
                (0.32, 225, [0, 0]),
                (0.07, 612, [490, 0]),
                (0.91, 431, [0, 343]),
                (0., 2049, [2049, 2049]),
                (1., 211, [0, 0]),
                (0.000001, 573, [0, 430]),
            ] {
                paired.prepare_channels(frequency, len, quiet, rate);
                for (bank, channels) in separate.iter_mut().zip(quiet) {
                    bank.prepare_at(frequency, len, channels, rate);
                }
                for i in 0..len {
                    let signals = std::array::from_fn(|ch| {
                        if i < quiet[ch] {
                            return if ch == 0 { 0. } else { -0. };
                        }
                        ((i as f64 * 0.075) + (ch as f64)).sin()
                    });
                    let (high, low) = paired.split_channels(signals);
                    for ch in 0..2 {
                        let (a, b) = separate[ch].split(signals[ch]);
                        assert_eq!(
                            [high[ch], low[ch]].map(f64::to_bits),
                            [a, b].map(f64::to_bits)
                        );
                    }
                }
            }
        }
    }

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
    fn paired_output_cuts_match_each_tick_through_bypass_and_near_dc() {
        let mut paired = StereoCuts::default();
        let mut separate = StereoCuts::default();
        for pair in 0..1600 {
            let dry = match pair % 127 {
                0 => [[0.9, 0.], [0., -0.8]],
                1 => [[1e-31, -0.], [-0., 1e-28]],
                _ => [[0., -0.]; 2],
            };
            let mix = match pair % 500 {
                0..=169 => [1.; 2],
                170..=275 => [0.; 2],
                276..=362 => [0., 1.],
                _ => [1., 0.],
            };
            let rate = if pair % 200 < 123 { 96000. } else { 44100. };
            let cutoffs = if pair % 211 > 108 {
                [[0.72, 0.04], [0.58, 0.15]]
            } else {
                [[0., 1e-10], [0.0006, 0.]]
            };
            let result = paired.group(dry, cutoffs, [mix; 2], rate);
            for i in 0..2 {
                let want = separate.console(dry[i], cutoffs[i], mix, rate);
                assert_eq!(result[i].map(f64::to_bits), want.map(f64::to_bits));
            }
        }
    }

    #[test]
    fn grouped_output_cuts_follow_per_tick_control_and_bypass_changes() {
        let mut grouped = StereoCuts::default();
        let mut separate = StereoCuts::default();
        for i in 0..720 {
            let input = [[0.97, -0.57], [0., -0.], [1e-30, 0.], [-0.1, 0.1]];
            let targets = if i % 73 == 0 {
                [[0., 1e-12], [0.64, 0.], [0.0001, 0.003], [1., 1e-9]]
            } else {
                [[0.93, 0.032], [0.72, 0.023], [0.51, 0.01], [0.33, 0.008]]
            };
            let mix = match i % 160 {
                0..=39 => [[0.; 2]; 4],
                40..=100 => [[0., 0.1], [0.23, 1.], [0.91, 0.11], [1., 0.]],
                _ => [[1.; 2]; 4],
            };
            let result = grouped.group(input, targets, mix, 96_000.);
            for tick in 0..4 {
                let want = separate.console(input[tick], targets[tick], mix[tick], 96_000.);
                assert_eq!(result[tick].map(f64::to_bits), want.map(f64::to_bits));
            }
        }
    }

    #[test]
    fn releasing_console_poles_before_the_cascade_preserves_their_state() {
        let mut actual = [Pole::default(); 21];
        let mut reference = actual;
        for i in 0..3200 {
            let frequency = [1., 0.002, 0.001, 0.0009, 0., 1e-12, 0.7][(i / 111) % 7];
            let dry = match i % 401 {
                0 => -0.,
                1 => 1.,
                2 => -0.6,
                3..=23 => 1e-31,
                _ => 0.,
            };
            release_console(&mut actual, frequency);
            let mut a = dry;
            let mut b = dry;
            for (x, y) in actual.iter_mut().zip(&mut reference) {
                a = x.filter(a, frequency);
                y.release_near_dc(frequency * 0.02);
                b = y.resonant(b, frequency, 1.);
                assert_eq!(a.to_bits(), b.to_bits());
                assert_eq!(x.position.to_bits(), y.position.to_bits());
                assert_eq!(x.angle.to_bits(), y.angle.to_bits());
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
    fn stereo_cut_depth_and_silence_match_two_independent_banks() {
        for high in [true, false] {
            let mut stereo = VariableCut::<2>::default();
            let mut separate = [VariableCut::<1>::default(), VariableCut::default()];
            for block in 0..180 {
                let depth = [27.95, 1., 2.999, 4.2, 23., 1.5][block % 6];
                let count = if block % 39 == 1 { 2049 } else { 17 };
                let quiet = if block % 2 == 0 {
                    [count, 0]
                } else {
                    [0, count]
                };
                stereo.prepare(depth, count, quiet);
                for (channel, q) in separate.iter_mut().zip(quiet) {
                    channel.prepare(depth, count, [q]);
                }
                for tick in 0..count {
                    let f = [1., 0., 0.9, 0.0008, 0.15, 1e-9][(block + tick / 41) % 6];
                    let input = quiet.map(|q| if q > 0 { -0. } else { 0.42 });
                    let rate = [96_000., 44_100., 48_000.][block % 3];
                    let actual = if high {
                        stereo.highpass(input, f, rate)
                    } else {
                        stereo.lowpass(input, f, rate)
                    };
                    for ((channel, x), out) in separate.iter_mut().zip(input).zip(actual) {
                        let [expected] = if high {
                            channel.highpass([x], f, rate)
                        } else {
                            channel.lowpass([x], f, rate)
                        };
                        assert_eq!(out.to_bits(), expected.to_bits());
                    }
                }
            }
        }
    }

    #[test]
    fn adjacent_cut_ticks_preserve_independent_lane_histories() {
        fn run<const HIGH: bool>() {
            let mut pair = VariableCut::<2>::default();
            let mut separate = [VariableCut::<1>::default(), VariableCut::default()];
            for block in 0..108 {
                let rate = [44_100., 96_000., 192_000.][block % 3];
                let depth = [27.99, 1., 2.999, 28., 3.2, 1.5][block % 6];
                let frames = [31, 2049, 2, 157, 2047, 1][block % 6];
                let quiet = if block % 4 < 2 {
                    [frames, 0]
                } else {
                    [0, frames]
                };
                pair.prepare(depth, frames, quiet);
                for (channel, q) in separate.iter_mut().zip(quiet) {
                    channel.prepare(depth, frames, [q]);
                }
                let cutoff = |i: usize| [0.02, 1., 0., 1e-9, 0.3, 0.75][(i / 67 + block) % 6];
                let signal = |i: usize| {
                    quiet.map(|q| {
                        if q > 0 {
                            -0.
                        } else if i.is_multiple_of(79) {
                            2.
                        } else {
                            -0.43
                        }
                    })
                };
                let mut tick = 0;
                while tick < frames {
                    let actual = if tick + 1 < frames {
                        pair.group::<HIGH, 2>(
                            [signal(tick), signal(tick + 1)],
                            [cutoff(tick), cutoff(tick + 1)],
                            rate,
                        )
                    } else {
                        [
                            pair.group::<HIGH, 1>([signal(tick)], [cutoff(tick)], rate)[0],
                            [0.; 2],
                        ]
                    };
                    for frame in actual.into_iter().take(frames - tick) {
                        for ((channel, input), out) in
                            separate.iter_mut().zip(signal(tick)).zip(frame)
                        {
                            let [reference] = if HIGH {
                                channel.highpass([input], cutoff(tick), rate)
                            } else {
                                channel.lowpass([input], cutoff(tick), rate)
                            };
                            assert_eq!(out.to_bits(), reference.to_bits());
                        }
                        tick += 1;
                    }
                }
            }
        }
        run::<false>();
        run::<true>();
    }

    #[test]
    fn variable_cut_keeps_a_briefly_idle_stage_until_the_timeout() {
        for idle in [1, 2047, 2048] {
            let mut filter = VariableCut::default();
            filter.prepare(2., 1, [0]);
            filter.lowpass([0.25], 0.5, 96_000.);
            filter.prepare(1., idle, [0]);
            for _ in 0..idle {
                filter.lowpass([0.], 0.5, 96_000.);
            }
            filter.prepare(2., 1, [0]);
            let stage = &filter.poles[1].0[0];
            assert_eq!(stage.position == 0., idle == 2048);
            assert_eq!(stage.angle == 0., idle == 2048);
        }
    }
}
