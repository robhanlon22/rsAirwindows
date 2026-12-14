//! Fixed-step and fractional-rate reverbs. The delay network runs only when
//! the input accumulator fills. Interpolate its three latest stereo outputs
//! at the host rate, retaining the fractional phase across block boundaries.
use super::{Clock, Delay, Early, Resampler, Tail};

#[derive(Default)]
pub(crate) struct Interpolator {
    sampler: Resampler,
    noise: crate::noise::Stereo,
}

impl Interpolator {
    /// The callback consumes and produces one frame at the network rate.
    pub(crate) fn render(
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
#[derive(Default, Clone, Copy)]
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
pub(crate) struct PearChain<const N: usize>([[Pear; N]; 2]);

impl<const N: usize> Default for PearChain<N> {
    fn default() -> Self {
        Self([[Pear::default(); N]; 2])
    }
}

impl<const N: usize> PearChain<N> {
    pub(crate) fn process(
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
pub(crate) struct Reflections {
    pub early: Early,
    tail: Tail,
}

impl Reflections {
    pub(crate) fn new(early: Early, lengths: [[usize; 6]; 6]) -> Self {
        Self {
            early,
            tail: Tail::new(lengths),
        }
    }
    pub(crate) fn reset(&mut self) {
        self.early.reset();
        self.tail.reset();
    }
    pub(crate) fn process(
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

pub(crate) fn regeneration(value: f32) -> f64 {
    let limit = (0.0009765625 + 0.0009765625 + 0.001953125) * 0.3333333;
    (1.0 - (1.0 - f64::from(value)).powf(3.0)) * limit
}

const PREDELAY: usize = 15000;
pub(crate) struct Predelay([Delay; 2]);

impl Default for Predelay {
    fn default() -> Self {
        Self(std::array::from_fn(|_| Delay::new(PREDELAY)))
    }
}

impl Predelay {
    pub(crate) fn reset(&mut self) {
        for tap in &mut self.0 {
            tap.reset();
        }
    }
    pub(crate) fn length(control: f32, rate: &Clock) -> usize {
        (f64::from(PREDELAY as f32 * control) * rate.step) as usize
    }
    pub(crate) fn process(&mut self, input: [f64; 2], length: usize) -> [f64; 2] {
        std::array::from_fn(|i| self.0[i].push(input[i], length))
    }
}
