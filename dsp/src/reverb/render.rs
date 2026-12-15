//! Fixed-step and fractional-rate reverbs. The delay network runs only when
//! the input accumulator fills. Interpolate its three latest stereo outputs
//! at the host rate, retaining the fractional phase across block boundaries.
use super::{Clock, Delay, Early, Resampler, Tail};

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
        let [left, right] = buffers;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(input) = self.sampler.accumulate(dry, rate) {
                self.sampler.push(network(input));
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
pub struct PearChain<const N: usize>([[Pear; N]; 2]);

impl<const N: usize> Default for PearChain<N> {
    fn default() -> Self {
        Self([[Pear::default(); N]; 2])
    }
}

impl<const N: usize> PearChain<N> {
    pub fn process(
        &mut self,
        mut frame: [f64; 2],
        frequency: f64,
        sensitivity: [f64; N],
    ) -> [f64; 2] {
        if frequency < 1.0 {
            for (sample, stages) in frame.iter_mut().zip(&mut self.0) {
                for (filter, amount) in stages.iter_mut().zip(sensitivity) {
                    *sample = filter.process(*sample, frequency, amount);
                }
            }
        }
        frame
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
        rectify: bool,
        filter: impl FnOnce([f64; 2]) -> [f64; 2],
    ) -> [f64; 2] {
        let early = self.early.process(input);
        let tail = self
            .tail
            .process(filter(early), regen, 0.001953125, rectify);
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
        self.sampler
            .render(&rate, gain, f64::from(mix), precision, buffers, |input| {
                let input = self.predelay.process(input, length);
                self.room
                    .process(input, regen, f64::from(early), false, &mut filter)
            })
    }
}

const PREDELAY: usize = 15000;
#[derive(Debug)]
pub struct Predelay([Delay; 2]);

impl Default for Predelay {
    fn default() -> Self {
        Self(std::array::from_fn(|_| Delay::new(PREDELAY)))
    }
}

impl Predelay {
    pub fn reset(&mut self) {
        for tap in &mut self.0 {
            tap.reset();
        }
    }

    pub fn length(control: f32, rate: &Clock) -> usize {
        (f64::from(PREDELAY as f32 * control) * rate.step) as usize
    }

    pub fn process(&mut self, input: [f64; 2], length: usize) -> [f64; 2] {
        std::array::from_fn(|i| self.0[i].push(input[i], length))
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
        continuous: bool,
    ) -> Option<[f64; 2]> {
        self.phase += step;
        for (sum, sample) in self.sum.iter_mut().zip(input) {
            *sum += sample * step;
        }
        if self.phase <= limit {
            return None;
        }
        self.phase = if continuous { self.phase - limit } else { 0.0 };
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

/// The center of this control plays both signals at unity. The first half
/// fades in the room, the second half fades out the direct signal.
#[derive(Debug)]
pub struct WetDry {
    wet: f64,
    dry: f64,
}

impl WetDry {
    pub fn new(control: f32) -> Self {
        let wet = f64::from(control) * 2.0;
        Self {
            wet: wet.clamp(0.0, 1.0),
            dry: (2.0 - wet).clamp(0.0, 1.0),
        }
    }

    #[inline]
    pub fn mix(&self, wet: [f64; 2], dry: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|ch| wet[ch] * self.wet + dry[ch] * self.dry)
    }
}

/// A two-sample average. Skipping a frame leaves the stored pair unchanged.
#[derive(Debug, Default)]
pub struct Average([f64; 2]);

impl Average {
    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let previous = std::mem::replace(&mut self.0, input);
        std::array::from_fn(|ch| (input[ch] + previous[ch]) * 0.5)
    }
}
