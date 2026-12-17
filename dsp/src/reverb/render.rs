//! Fixed-step and fractional-rate reverbs. The delay network runs only when
//! the input accumulator fills. Interpolate its three latest stereo outputs
//! at the host rate, retaining the fractional phase across block boundaries.
use super::{Clock, CompensatedDelay, Early, FirstTap, PhaseReset, Resampler, Tail};

#[derive(Debug, Default)]
pub struct Interpolator {
    sampler: Resampler,
    noise: crate::noise::Stereo,
}

impl Interpolator {
    /// The callback consumes and produces one frame at the network rate.
    pub fn render(
        &mut self,
        rate: &Clock,
        gain: f64,
        wet: f64,
        precision: crate::Precision,
        buffers: [&mut [f64]; 2],
        mut network: impl FnMut([f64; 2]) -> [f64; 2],
    ) {
        self.render_at(rate, gain, wet, precision, buffers, |_, input| {
            network(input)
        });
    }

    fn render_at(
        &mut self,
        rate: &Clock,
        gain: f64,
        wet: f64,
        precision: crate::Precision,
        buffers: [&mut [f64]; 2],
        mut network: impl FnMut(usize, [f64; 2]) -> [f64; 2],
    ) {
        let [left, right] = buffers;
        for (offset, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let dry = self.noise.input(*l, *r);
            if let Some(input) = self.sampler.accumulate(dry, rate) {
                self.sampler.push(network(offset, input));
            }
            let output = self.sampler.interpolate(rate, gain);
            let mixed = std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet));
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

/// A level-dependent low-pass stage with a first-difference predictor.
#[derive(Debug, Default, Clone, Copy)]
struct Pear {
    sample: f64,
    slew: f64,
}

impl Pear {
    fn process(&mut self, input: f64, frequency: f64, sensitivity: f64) -> f64 {
        let mix = (frequency * (1.0 + input * sensitivity)).abs().min(1.0);
        let slew = (input - self.sample + self.slew) * mix * 0.5;
        self.sample = mix * input + (1.0 - mix) * (self.sample + self.slew);
        self.slew = slew;
        self.sample
    }
}

/// A chain of Pear filters per channel. Each stage has its own sensitivity.
#[derive(Debug)]
pub struct PearChain<const N: usize> {
    stages: [[Pear; N]; 2],
    peaks: [f64; 2],
    idle: crate::stages::Idle,
}

impl<const N: usize> Default for PearChain<N> {
    fn default() -> Self {
        Self {
            stages: [[Pear::default(); N]; 2],
            peaks: [0.0; 2],
            idle: Default::default(),
        }
    }
}

impl<const N: usize> PearChain<N> {
    pub fn process(
        &mut self,
        mut frame: [f64; 2],
        frequency: f64,
        sensitivity: [f64; N],
    ) -> [f64; 2] {
        // Count actual network ticks. Derez can skip many host samples.
        let enabled = frequency < 1.0;
        let restart = self.idle.expired_on_resume(enabled, 1);
        if !enabled {
            self.release_quiet_channels(frame);
            return frame;
        }

        self.peaks = frame.map(f64::abs);
        for (sample, stages) in frame.iter_mut().zip(&mut self.stages) {
            if restart {
                stages.fill(Pear {
                    sample: *sample,
                    slew: 0.0,
                });
            }
            for (filter, amount) in stages.iter_mut().zip(sensitivity) {
                *sample = filter.process(*sample, frequency, amount);
            }
        }
        frame
    }

    // A single enabled tick can keep restarting the idle timer. Let a
    // quiet side lose its old prediction even during intermittent bypass.
    fn release_quiet_channels(&mut self, frame: [f64; 2]) {
        for (ch, input) in frame.into_iter().enumerate() {
            let amount = crate::math::quiet_release(&mut self.peaks[ch], input, 1.0);
            if amount > 0.0 {
                for stage in &mut self.stages[ch] {
                    stage.sample = crate::noise::flush_tiny(stage.sample * (1.0 - amount));
                    stage.slew = crate::noise::flush_tiny(stage.slew * (1.0 - amount));
                }
            }
        }
    }
}

/// Common early-reflection and decay path. Each processor supplies its own
/// filter between the two networks and controls how much early sound is mixed in.
#[derive(Debug)]
pub struct Reflections {
    pub early: Early,
    tail: Tail,
}

impl Reflections {
    pub fn new(early: Early, lengths: [[usize; 6]; 6]) -> Self {
        Self {
            early,
            tail: Tail::new(lengths),
        }
    }

    pub fn reset(&mut self) {
        self.early.reset();
        self.tail.reset();
    }

    pub fn process(
        &mut self,
        input: [f64; 2],
        regen: f64,
        early_level: f64,
        first_tap: FirstTap,
        filter: impl FnOnce([f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        let early = self.early.process(input);
        let tail = self
            .tail
            .process(filter(early), regen, 0.001953125, first_tap);
        std::array::from_fn(|i| tail[i] + early[i] * early_level)
    }
}

pub fn regeneration(value: f32) -> f64 {
    let limit = (0.0009765625 + 0.0009765625 + 0.001953125) * 0.3333333;
    (1.0 - (1.0 - f64::from(value)).powf(3.0)) * limit
}

pub const PREDELAY_CONTROLS: &[crate::Parameter; 6] = &[
    crate::Parameter::new("Regen", 0.5),
    crate::Parameter::new("Derez", 1.0),
    crate::Parameter::new("Filter", 0.5),
    crate::Parameter::new("EarlyRF", 0.5),
    crate::Parameter::new("Predlay", 0.0),
    crate::Parameter::new("Dry/Wet", 0.5),
];

#[derive(Debug)]
pub struct PredelayedRoom {
    sampler: Interpolator,
    room: Reflections,
    predelay: Predelay,
}

impl PredelayedRoom {
    pub fn new(early: Early, late: [[usize; 6]; 6]) -> Self {
        Self {
            sampler: Interpolator::default(),
            room: Reflections::new(early, late),
            predelay: Predelay::default(),
        }
    }

    pub fn reset(&mut self) {
        self.sampler = Interpolator::default();
        self.room.reset();
        self.predelay.reset();
    }

    pub fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        gain: f64,
        buffers: [&mut [f64]; 2],
        mut filter: impl FnMut([f64; 2]) -> [f64; 2],
    ) {
        let &[regen, derez, _, early, predelay, mix] = params;
        let rate = Clock::fixed(derez, sample_rate);
        let regen = regeneration(regen);
        let length = Predelay::length(predelay, &rate);
        let start = self.predelay.begin_block(buffers[0].len());
        self.sampler.render_at(
            &rate,
            gain,
            f64::from(mix),
            precision,
            buffers,
            |offset, input| {
                let input = self
                    .predelay
                    .process_at(input, length, start.wrapping_add(offset));
                self.room.process(
                    input,
                    regen,
                    f64::from(early),
                    FirstTap::Signed,
                    &mut filter,
                )
            },
        );
    }
}

const PREDELAY: usize = 15000;
#[derive(Debug)]
pub struct Predelay {
    delay: CompensatedDelay<[f64; 2]>,
    frames: usize,
}

impl Default for Predelay {
    fn default() -> Self {
        Self {
            delay: CompensatedDelay::new(PREDELAY),
            frames: 0,
        }
    }
}

impl Predelay {
    pub fn reset(&mut self) {
        self.delay.reset();
        self.frames = 0;
    }

    pub fn length(control: f32, rate: &Clock) -> usize {
        (f64::from(PREDELAY as f32 * control) * rate.step) as usize
    }

    /// Render one tick at full resolution. For a variable clock, report
    /// elapsed host frames with [Self::begin_block] and [Self::process_at].
    pub fn process(&mut self, input: [f64; 2], length: usize) -> [f64; 2] {
        // A single tank update at full resolution takes two host frames.
        let at = self.begin_block(2).wrapping_add(1);
        self.process_at(input, length, at)
    }

    /// Starting host frame for this block, even if the tank never ticks.
    pub fn begin_block(&mut self, count: usize) -> usize {
        let first = self.frames.wrapping_add(1);
        self.frames = self.frames.wrapping_add(count);
        first
    }

    /// Process a tank tick at its host frame, measured from [Self::begin_block].
    pub fn process_at(&mut self, input: [f64; 2], length: usize, frame: usize) -> [f64; 2] {
        self.delay.push(input, length, frame)
    }
}

/// Reverbs whose input is a plain block sum (without trapezoid averaging).
#[derive(Debug)]
pub struct Accumulator {
    phase: f64,
    sum: [f64; 2],
    points: [[f64; 2]; 3],
}

impl Default for Accumulator {
    fn default() -> Self {
        Self {
            phase: 1.0,
            sum: [0.0; 2],
            points: [[0.0; 2]; 3],
        }
    }
}

impl Accumulator {
    /// Keep the expanded polynomial here. Its intermediate rounding differs
    /// from interpolation via two linear segments.
    pub fn quadratic(&self, trim: f64, gain: f64) -> [f64; 2] {
        let x = self.phase * trim;
        let [a, b, c] = self.points;
        std::array::from_fn(|ch| {
            (b[ch] + c[ch] * (1.0 - x) * (1.0 - x) + b[ch] * 2.0 * (1.0 - x) * x + a[ch] * x * x)
                * gain
        })
    }

    pub fn accumulate(
        &mut self,
        input: [f64; 2],
        step: f64,
        limit: f64,
        reset: PhaseReset,
    ) -> Option<[f64; 2]> {
        self.phase += step;
        for (sum, sample) in self.sum.iter_mut().zip(input) {
            *sum += sample * step;
        }
        if self.phase <= limit {
            return None;
        }
        self.phase = reset.next(self.phase, limit);
        Some(std::mem::take(&mut self.sum))
    }

    pub fn push(&mut self, frame: [f64; 2]) {
        self.points = [frame, self.points[0], self.points[1]];
    }

    pub fn interpolate(&self, trim: f64, gain: f64) -> [f64; 2] {
        let x = self.phase * trim;
        let [a, b, c] = self.points;
        std::array::from_fn(|ch| {
            let cb = c[ch] * (1.0 - x) + b[ch] * x;
            let ba = b[ch] * (1.0 - x) + a[ch] * x;
            (b[ch] + cb * (1.0 - x) + ba * x) * gain
        })
    }
}

/// A two-sample average. Skipping a frame leaves the stored pair unchanged.
#[derive(Debug, Default)]
pub struct Average([f64; 2]);

impl Average {
    /// Keep the latest wet sample even at the direct rate. When
    /// interpolation resumes the other half must come from this block
    /// or the one immediately before it.
    #[inline]
    pub fn smooth_interpolated(&mut self, input: [f64; 2], period: i32) -> [f64; 2] {
        if period > 1 {
            self.process(input)
        } else {
            self.0 = input;
            input
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let previous = std::mem::replace(&mut self.0, input);
        std::array::from_fn(|ch| (input[ch] + previous[ch]) * 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::{Average, PearChain};
    use crate::stages::HISTORY_FRAMES;

    #[test]
    fn resuming_interpolation_uses_the_last_direct_sample() {
        let mut average = Average::default();
        assert_eq!(average.smooth_interpolated([0.5, -0.5], 2), [0.25, -0.25]);
        assert_eq!(average.smooth_interpolated([0.25, -0.25], 1), [0.25, -0.25]);
        assert_eq!(average.smooth_interpolated([0.; 2], 2), [0.125, -0.125]);
    }

    #[test]
    fn a_brief_bypass_preserves_a_live_filter_until_the_timeout() {
        let input = [0.25, -0.5];
        let sensitivity = [1.; 2];
        for gap in [HISTORY_FRAMES - 1, HISTORY_FRAMES] {
            let mut filters = PearChain::default();
            filters.process(input, 0.2, sensitivity);
            for _ in 0..gap {
                assert_eq!(filters.process(input, 1., sensitivity), input);
            }

            let output = filters.process([-0.5, 0.25], 0.25, sensitivity);
            if gap == HISTORY_FRAMES {
                assert_eq!(output, [-0.5, 0.25]);
            } else {
                let mut held = PearChain::default();
                held.process(input, 0.2, sensitivity);
                assert_eq!(output, held.process([-0.5, 0.25], 0.25, sensitivity));
            }
        }
    }

    #[test]
    fn quiet_channels_release_independently_during_intermittent_bypass() {
        let mut both = PearChain::default();
        let mut live = PearChain::default();
        let sensitivity = [0.125, 1., 1.];
        for _ in 0..128 {
            both.process([0.25, 0.5], 0.2, sensitivity);
            live.process([0.25, 0.5], 0.2, sensitivity);
        }
        let mut quiet = 0.;
        for _ in 0..8 {
            for _ in 0..1024 {
                both.process([0., 0.375], 1., sensitivity);
            }
            let [left, right] = both.process([0., 0.375], 0.02, sensitivity);
            assert_eq!(right, live.process([0., 0.375], 0.02, sensitivity)[1]);
            quiet = left;
        }
        assert!(quiet.abs() < 1e-10, "{quiet}");
    }
}
