//! Position and slope filters shared by the consoles and guitar processors.
use crate::{math, stages::DampedDepth};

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

    #[inline]
    fn cut(&mut self, input: f64, frequency: f64) -> f64 {
        self.release_near_dc(frequency);
        self.filter(input, frequency)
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

/// Map the two cutoff controls in Cabs2 and the console strips.
/// Keep the low-pass minimum before applying the rate exponent.
pub fn cutoffs(lowpass: f64, highpass: f64, scale: f64) -> [f64; 2] {
    [lowpass.max(0.002).powf(scale), highpass.powf(scale + 2.0)]
}

/// The fixed stereo cascade shared by Cabs2, ConsoleH and ConsoleX2.
#[derive(Debug, Default)]
pub struct StereoCuts {
    high: [[Pole; 2]; 21],
    low: [[Pole; 2]; 13],
    high_active: bool,
    low_active: bool,
}

impl StereoCuts {
    /// Discard a bypassed section once, leaving the other history intact.
    #[inline]
    pub fn process(&mut self, mut frame: [f64; 2], [low, high]: [f64; 2]) -> [f64; 2] {
        // Both channels can advance together within each stage.
        if high > 0.0 {
            let mut bass = frame;
            for [left, right] in &mut self.high {
                bass[0] = left.cut(bass[0], high);
                bass[1] = right.cut(bass[1], high);
                frame[0] -= bass[0] * (1.0 / 21.0);
                frame[1] -= bass[1] * (1.0 / 21.0);
            }
        } else if self.high_active {
            self.high = Default::default();
        }
        self.high_active = high > 0.0;
        if low < 1.0 {
            for [left, right] in &mut self.low {
                frame[0] = left.cut(frame[0], low);
                frame[1] = right.cut(frame[1], low);
            }
        } else if self.low_active {
            self.low = Default::default();
        }
        self.low_active = low < 1.0;
        frame
    }
}

/// The two ConsoleX3 filter banks have independent depth controls.
#[derive(Debug, Default)]
pub(crate) struct VariableCut {
    poles: [Pole; 28],
    depth: DampedDepth<28, 1>,
    active: bool,
}
impl VariableCut {
    pub(crate) fn prepare(&mut self, count: usize, frames: usize, quiet: usize) {
        self.depth
            .prepare(&mut self.poles, count, frames, [quiet], |pole, _, gain| {
                pole.attenuate(gain);
            });
    }

    fn stages(&mut self) -> &mut [Pole] {
        self.active = true;
        &mut self.poles[..self.depth.active_count()]
    }

    pub(crate) fn reset(&mut self) {
        self.poles.fill(Pole::default());
        self.depth = DampedDepth::default();
        self.active = false;
    }

    fn bypass(&mut self) {
        if self.active {
            // The cutoff can move back into range in this block.
            // Keep the depth selected at the block boundary.
            self.poles.fill(Pole::default());
            self.active = false;
        }
    }

    #[inline]
    pub(crate) fn highpass(&mut self, mut sample: f64, frequency: f64, weight: f64) -> f64 {
        if frequency <= 0.0 {
            self.bypass();
            return sample;
        }
        let mut low = sample;
        for pole in self.stages() {
            low = pole.cut(low, frequency);
            sample -= low * weight;
        }
        sample
    }

    #[inline]
    pub(crate) fn lowpass(&mut self, mut sample: f64, frequency: f64) -> f64 {
        if frequency >= 1.0 {
            self.bypass();
            return sample;
        }
        for pole in self.stages() {
            sample = pole.cut(sample, frequency);
        }
        sample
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
        let count = (depth.ceil() as usize).min(self.poles.len());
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
        let requested = self.depth.active_count();
        let count = self.selection.advance(requested, self.rate);
        // Keep the residual normalized even on a jump from 3 to 35
        // poles, or a reversal with several partly audible taps.
        let strength = requested as f64 * self.weight;
        let level = self.normalization.at_rate(strength, self.rate);
        let weight = if level == strength && self.selection.settled() {
            self.weight
        } else {
            level / self.selection.total().max(1.)
        };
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
                pole.cut(sample, frequency)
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
    fn ordinary_cutoffs_follow_the_original_position_and_angle() {
        let mut plain = Pole::default();
        let mut cut = Pole::default();
        for frequency in [0.8, 0.00002, 0.001, 0.1, 1.0] {
            for i in 0..512 {
                let sample = (0.11 * f64::from(i)).sin();
                assert_eq!(plain.filter(sample, frequency), cut.cut(sample, frequency));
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
        assert!((0.99..1.).contains(&pole.cut(0., 1e-12)));
        for _ in 0..10_000 {
            pole.cut(0., 1e-12);
        }
        assert_eq!(pole.position, 0.);
        assert_eq!(pole.angle, 0.);
        assert_eq!(pole.cut(0., 0.5), 0.);
    }

    #[test]
    fn variable_cut_keeps_a_briefly_idle_stage_until_the_timeout() {
        for idle in [1, 2047, 2048] {
            let mut filter = VariableCut::default();
            filter.prepare(2, 1, 0);
            filter.lowpass(0.25, 0.5);
            filter.prepare(1, idle, 0);
            for _ in 0..idle {
                filter.lowpass(0., 0.5);
            }
            filter.prepare(2, 1, 0);
            let stage = &filter.stages()[1];
            assert_eq!(stage.position == 0., idle == 2048);
            assert_eq!(stage.angle == 0., idle == 2048);
        }
    }
}
