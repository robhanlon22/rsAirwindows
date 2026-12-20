//! Five-by-five rooms with a delayed bass path, vibrato on line U and
//! level-dependent delays around the feedback matrix.
use super::{
    Banks, Clock, CompensatedDelay, Delay, Resampler, StereoDelay, delay_banks, diffuse_five,
    reset_banks,
};
use crate::{Kernel, Precision, noise, pear::Pole, propagation::Discontinuity};
use std::array;

type Frame = [f64; 2];
pub type Row = [f64; 5];
const PREDELAY: usize = 15000;
const BASS_DELAY: usize = 11000;

pub trait Profile: Send {
    const LENGTHS: [[usize; 5]; 5];
    const INPUT_BASS: f64;
    const FEEDBACK_FILTER: f64;
    const OUTPUT_FILTER: f64;
    const EXTRA_FILTER: bool;
    const BOOST_BASS: bool;
}

#[derive(Debug, Default)]
pub struct Bass([f64; 3]);
impl Bass {
    pub fn extract(&mut self, sample: f64) -> f64 {
        -crate::bass::extract(sample, &mut self.0)
    }
}

/// The first two Cathedrals excite their early reflections without the
/// sub-bass. Their late matrix receives it back after a second, longer delay.
#[derive(Debug)]
pub struct CathedralInput {
    predelay: StereoDelay,
    bass_delay: StereoDelay,
    bass: [Bass; 2],
}

impl CathedralInput {
    pub fn new(bass_delay: usize) -> Self {
        Self {
            predelay: StereoDelay::new(1014),
            bass_delay: StereoDelay::new(bass_delay),
            bass: Default::default(),
        }
    }

    pub fn reset(&mut self) {
        self.predelay.reset();
        self.bass_delay.reset();
        self.bass = Default::default();
    }

    pub fn split(&mut self, input: Frame, sensitivity: f64) -> (Frame, Frame) {
        let signal = self.predelay.process(input);
        let bass = array::from_fn(|ch| self.bass[ch].extract(signal[ch] * sensitivity) * 16.0);
        let early: Frame = array::from_fn(|ch| signal[ch] - bass[ch]);
        let delayed = self.bass_delay.process(bass);
        let late = array::from_fn(|ch| early[ch] + delayed[ch] * 2.0);
        (early, late)
    }
}

#[derive(Debug)]
pub struct Vibrato {
    phase: f64,
    previous: f64,
}

impl Vibrato {
    pub fn new(phase: f64) -> Self {
        Self {
            phase,
            previous: 0.0,
        }
    }

    pub fn allpass(&mut self, delay: &mut Delay, input: f64, seed: u32) -> f64 {
        const GAIN: f64 = 0.6180339887498949;
        let now = delay.fixed_allpass(input, GAIN);
        let previous = std::mem::replace(&mut self.previous, now);
        self.phase += f64::from(seed) * 5e-14;
        if self.phase > std::f64::consts::TAU {
            self.phase -= std::f64::consts::TAU;
        }
        let offset = self.phase.sin() + 1.0;
        if offset < 1.0 {
            now * (1.0 - offset) + now * offset
        } else {
            now * (1.0 - (offset - 1.0)) + previous * (offset - 1.0)
        }
    }
}

#[derive(Debug)]
struct Channel {
    bass_in: Bass,
    bass_out: Bass,
    vibrato: Vibrato,
    feedback: Row,
    filters: [[Pole; 2]; 5],
    delays: [Discontinuity<90, 1>; 5],
    output: Pole,
}

impl Channel {
    fn new(phase: f64) -> Self {
        Self {
            bass_in: Default::default(),
            bass_out: Default::default(),
            vibrato: Vibrato::new(phase),
            feedback: [0.0; 5],
            filters: Default::default(),
            delays: Default::default(),
            output: Default::default(),
        }
    }

    fn reset(&mut self, phase: f64) {
        self.bass_in = Default::default();
        self.bass_out = Default::default();
        self.vibrato = Vibrato::new(phase);
        self.feedback = [0.0; 5];
        self.filters = Default::default();
        self.delays = Default::default();
        self.output = Default::default();
    }

    fn feedback<P: Profile>(&mut self, row: Row, tuning: &Tuning) {
        for (i, sample) in row.into_iter().enumerate() {
            let mut filtered = self.filters[i][0].process(sample, tuning.damping);
            if P::EXTRA_FILTER && i != 0 {
                filtered = self.filters[i][1].process(filtered, tuning.damping);
            }
            self.feedback[i] = self.delays[i].limited(filtered, tuning.gain);
        }
    }
}

#[derive(Debug)]
struct Tuning {
    predelay: usize,
    bass_delay: usize,
    gain: crate::propagation::Drive,
    damping: f64,
    regen: f64,
}

#[derive(Debug)]
pub struct Hall<P> {
    predelay: CompensatedDelay<Frame>,
    bass_delay: CompensatedDelay<Frame>,
    banks: Banks<5>,
    channels: [Channel; 2],
    sampler: Resampler,
    monitor: crate::resample::WetClock,
    mix: crate::ramp::Controls<2>,
    random: noise::Stereo,
    frames: usize,
    damping: Option<f64>,
    noise: noise::Stereo,
    profile: std::marker::PhantomData<P>,
}

impl<P: Profile> Default for Hall<P> {
    fn default() -> Self {
        Self {
            predelay: CompensatedDelay::new(PREDELAY),
            bass_delay: CompensatedDelay::new(BASS_DELAY),
            banks: delay_banks(P::LENGTHS),
            channels: [Channel::new(0.0), Channel::new(std::f64::consts::FRAC_PI_4)],
            sampler: Default::default(),
            monitor: Default::default(),
            mix: Default::default(),
            random: Default::default(),
            frames: 0,
            damping: None,
            noise: Default::default(),
            profile: std::marker::PhantomData,
        }
    }
}

impl<P: Profile> Hall<P> {
    fn excite(&mut self, input: Frame, tuning: &Tuning, frame: usize) -> Frame {
        let signal = self.predelay.push(input, tuning.predelay, frame);
        let bass = array::from_fn(|ch| {
            self.channels[ch]
                .bass_in
                .extract(signal[ch] * P::INPUT_BASS)
                * 16.
        });
        let late = self.bass_delay.push(bass, tuning.bass_delay, frame);
        array::from_fn(|ch| signal[ch] - bass[ch] + late[ch] * 2.)
    }

    fn reflect(&mut self, input: Frame, tuning: &Tuning, frame: usize) -> Frame {
        let send = self.excite(input, tuning, frame);
        let seeds = [self.random.left, self.random.right];
        let taps: [Row; 2] = array::from_fn(|ch| {
            let channel = &mut self.channels[ch];
            let mut row = channel
                .feedback
                .map(|sample| send[ch] + sample * tuning.regen);
            for (stage, lines) in self.banks[ch].iter_mut().enumerate() {
                if stage > 0 {
                    row = diffuse_five(row);
                }
                for (i, (sample, line)) in row.iter_mut().zip(lines).enumerate() {
                    *sample = if stage == 4 && i == ch * 4 {
                        channel.vibrato.allpass(line, *sample, seeds[ch])
                    } else {
                        line.process(*sample)
                    };
                }
            }
            row
        });
        // Only the first feedback tap crosses to the opposite channel.
        let [mut left, mut right] = taps.map(diffuse_five);
        std::mem::swap(&mut left[0], &mut right[0]);
        self.channels[0].feedback::<P>(left, tuning);
        self.channels[1].feedback::<P>(right, tuning);
        array::from_fn(|ch| {
            let [a, b, c, d, e] = taps[ch];
            let output = (a + b + c + d + e) * 0.0008;
            if P::BOOST_BASS {
                output + self.channels[ch].bass_out.extract(output * 0.00186) * 32.0
            } else {
                output
            }
        })
    }
}

impl<P: Profile> Kernel<5> for Hall<P> {
    fn reset(&mut self) {
        self.predelay.reset();
        self.bass_delay.reset();
        reset_banks(&mut self.banks);
        self.channels[0].reset(0.0);
        self.channels[1].reset(std::f64::consts::FRAC_PI_4);
        self.sampler = Default::default();
        self.monitor = Default::default();
        self.mix = Default::default();
        self.random = Default::default();
        self.frames = 0;
        self.damping = None;
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[top, regen, derez, predelay, mix] = params;
        let clock = Clock::fixed(derez, sample_rate);
        let step = clock.step;
        let target = (P::FEEDBACK_FILTER / step).min(1.0);
        let mut tuning = Tuning {
            predelay: (f64::from(PREDELAY as f32 * predelay) * step) as usize,
            bass_delay: (BASS_DELAY as f64 * step) as usize,
            gain: {
                let mut drive =
                    crate::propagation::Drive::top(top, crate::resample::WetClock::BASE);
                drive.gain *= 2.5e-05;
                drive
            },
            damping: self.damping.unwrap_or(target),
            regen: (1.0 - (1.0 - f64::from(regen)).powf(3.0)) * 0.00029,
        };
        let frequency = P::OUTPUT_FILTER;
        let mix = f64::from(mix) * 2.0;
        let dry = (2.0 - mix).clamp(0.0, 1.0);
        let wet = if mix > 1.0 { 1.0 } else { mix * mix };
        for (l, r) in left.iter_mut().zip(right) {
            let original = self.noise.input(*l, *r);
            if let Some(sample) = self.monitor.input(original, sample_rate) {
                self.frames = self.frames.wrapping_add(1);
                if let Some(input) = self.sampler.accumulate(sample, &clock) {
                    // Switching the predictor between tracking and smoothing
                    // can pump its stored slope around the feedback loop.
                    // Advance once per tank tick, even across short host blocks.
                    if tuning.damping != target {
                        tuning.damping =
                            target.clamp(tuning.damping - 0.005, tuning.damping + 0.005);
                    }
                    self.damping = Some(tuning.damping);
                    let response = self.reflect(input, &tuning, self.frames);
                    self.sampler.push(response);
                }
                let output = self.sampler.interpolate(&clock, 0.125);
                self.monitor.push(array::from_fn(|ch| {
                    self.channels[ch]
                        .output
                        .process(output[ch].clamp(-1., 1.), frequency)
                }));
                self.random.advance();
            }
            let [wet, dry] = self.mix.follow([wet, dry], sample_rate);
            let output = self.monitor.smooth();
            let frame = array::from_fn(|ch| output[ch] * wet + original[ch] * dry);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Bass;

    #[test]
    fn sub_bass_recovers_from_a_sustained_overload() {
        // A 4,096 burst with a send near 0.002 reaches about 8 at
        // the filter. Check its output before a host can silence it.
        for level in [8., -8.] {
            let mut bass = Bass::default();
            for _ in 0..8192 {
                assert!(bass.extract(level).is_finite());
            }
            for _ in 0..8192 {
                assert!(bass.extract(0.).is_finite());
            }
            assert_eq!(bass.extract(0.), 0.);
        }
    }
}
