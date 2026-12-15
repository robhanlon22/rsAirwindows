//! Five-by-five rooms with a delayed bass path, vibrato on line U and
//! level-dependent delays around the feedback matrix.
use super::{Banks, Clock, Delay, Resampler, delay_banks, reset_banks};
use crate::{Kernel, Precision, noise, propagation::Discontinuity};
use std::array;

type Frame = [f64; 2];
type Row = [f64; 5];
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
struct Bass([f64; 3]);
impl Bass {
    fn extract(&mut self, mut sample: f64, bounded: bool) -> f64 {
        for state in &mut self.0 {
            sample = if bounded {
                crate::math::bass_stage(state, sample)
            } else {
                let gain = 0.5 + (sample * 0.5).abs();
                let output = *state + (*state - sample).sin() * gain;
                *state = output * gain;
                output
            };
        }
        (-sample).clamp(-0.25, 0.25)
    }
}

#[derive(Debug, Default)]
struct Pear {
    sample: f64,
    slew: f64,
}

impl Pear {
    fn process(&mut self, input: f64, frequency: f64) -> f64 {
        let slew = (input - self.sample + self.slew) * frequency * 0.5;
        self.sample = frequency * input + (1.0 - frequency) * (self.sample + self.slew);
        self.slew = slew;
        self.sample
    }
}

#[derive(Debug)]
struct Vibrato {
    phase: f64,
    previous: f64,
}

impl Vibrato {
    fn allpass(&mut self, delay: &mut Delay, input: f64, seed: u32) -> f64 {
        const GAIN: f64 = 0.6180339887498949;
        let next = (delay.write + 1) % delay.samples.len();
        let send = input - delay.samples[next] * GAIN;
        let now = send * GAIN + delay.process(send);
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

fn diffuse([a, b, c, d, e]: Row) -> Row {
    [
        a * 3.0 - (b + c + d + e) * 2.0,
        b * 3.0 - (a + c + d + e) * 2.0,
        c * 3.0 - (a + b + d + e) * 2.0,
        d * 3.0 - (a + b + c + e) * 2.0,
        e * 3.0 - (a + b + c + d) * 2.0,
    ]
}

#[derive(Debug)]
struct Channel {
    predelay: Delay,
    bass_delay: Delay,
    bass_in: Bass,
    bass_out: Bass,
    vibrato: Vibrato,
    feedback: Row,
    filters: [[Pear; 2]; 5],
    delays: [Discontinuity; 5],
    output: Pear,
}

impl Channel {
    fn new(phase: f64) -> Self {
        Self {
            predelay: Delay::new(PREDELAY),
            bass_delay: Delay::new(BASS_DELAY),
            bass_in: Default::default(),
            bass_out: Default::default(),
            vibrato: Vibrato {
                phase,
                previous: 0.0,
            },
            feedback: [0.0; 5],
            filters: Default::default(),
            delays: Default::default(),
            output: Default::default(),
        }
    }

    fn reset(&mut self, phase: f64) {
        self.predelay.reset();
        self.bass_delay.reset();
        self.bass_in = Default::default();
        self.bass_out = Default::default();
        self.vibrato = Vibrato {
            phase,
            previous: 0.0,
        };
        self.feedback = [0.0; 5];
        self.filters = Default::default();
        self.delays = Default::default();
        self.output = Default::default();
    }

    fn excite<P: Profile>(&mut self, input: f64, tuning: &Tuning) -> Row {
        let signal = self.predelay.push(input, tuning.predelay);
        let bass = self.bass_in.extract(signal * P::INPUT_BASS, P::BOOST_BASS) * 16.0;
        let send = signal - bass + self.bass_delay.push(bass, tuning.bass_delay) * 2.0;
        self.feedback.map(|sample| send + sample * tuning.regen)
    }

    fn feedback<P: Profile>(&mut self, row: Row, tuning: &Tuning) {
        for (i, sample) in row.into_iter().enumerate() {
            let mut filtered = self.filters[i][0].process(sample, tuning.damping);
            if P::EXTRA_FILTER && i != 0 {
                filtered = self.filters[i][1].process(filtered, tuning.damping);
            }
            let limited = (filtered * tuning.gain).clamp(-0.222, 0.222);
            self.feedback[i] = self.delays[i].process(limited) / tuning.gain;
        }
    }
}

#[derive(Debug)]
struct Tuning {
    predelay: usize,
    bass_delay: usize,
    gain: f64,
    damping: f64,
    regen: f64,
}

#[derive(Debug)]
pub struct Hall<P> {
    banks: Banks<5>,
    channels: [Channel; 2],
    sampler: Resampler,
    noise: noise::Stereo,
    profile: std::marker::PhantomData<P>,
}

impl<P: Profile> Default for Hall<P> {
    fn default() -> Self {
        Self {
            banks: delay_banks(P::LENGTHS),
            channels: [Channel::new(0.0), Channel::new(std::f64::consts::FRAC_PI_4)],
            sampler: Default::default(),
            noise: Default::default(),
            profile: std::marker::PhantomData,
        }
    }
}

impl<P: Profile> Hall<P> {
    fn reflect(&mut self, input: Frame, tuning: &Tuning) -> Frame {
        let seeds = [self.noise.left, self.noise.right];
        let taps: [Row; 2] = array::from_fn(|ch| {
            let channel = &mut self.channels[ch];
            let mut row = channel.excite::<P>(input[ch], tuning);
            for (stage, lines) in self.banks[ch].iter_mut().enumerate() {
                if stage > 0 {
                    row = diffuse(row);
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
        let [mut left, mut right] = taps.map(diffuse);
        std::mem::swap(&mut left[0], &mut right[0]);
        self.channels[0].feedback::<P>(left, tuning);
        self.channels[1].feedback::<P>(right, tuning);
        array::from_fn(|ch| {
            let [a, b, c, d, e] = taps[ch];
            let output = (a + b + c + d + e) * 0.0008;
            if P::BOOST_BASS {
                output + self.channels[ch].bass_out.extract(output * 0.00186, true) * 32.0
            } else {
                output
            }
        })
    }
}

impl<P: Profile> Kernel<5> for Hall<P> {
    fn reset(&mut self) {
        reset_banks(&mut self.banks);
        self.channels[0].reset(0.0);
        self.channels[1].reset(std::f64::consts::FRAC_PI_4);
        self.sampler = Default::default();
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
        let scale = crate::math::scale(sample_rate);
        let desired = (f64::from(derez) / scale).clamp(0.0005, 1.0);
        let step = 1.0 / (1.0 / desired).floor();
        let clock = Clock::legacy(step);
        let tuning = Tuning {
            predelay: (f64::from(PREDELAY as f32 * predelay) * step) as usize,
            bass_delay: (BASS_DELAY as f64 * step) as usize,
            gain: Discontinuity::gain(top, sample_rate) * 2.5e-05,
            damping: (P::FEEDBACK_FILTER / step).min(1.0),
            regen: (1.0 - (1.0 - f64::from(regen)).powf(3.0)) * 0.00029,
        };
        let frequency = P::OUTPUT_FILTER / scale;
        let mix = f64::from(mix) * 2.0;
        let dry = (2.0 - mix).clamp(0.0, 1.0);
        let wet = if mix > 1.0 { 1.0 } else { mix * mix };
        for (l, r) in left.iter_mut().zip(right) {
            let original = self.noise.input(*l, *r);
            if let Some(input) = self.sampler.accumulate(original, &clock) {
                let response = self.reflect(input, &tuning);
                self.sampler.push(response);
            }
            let output = self.sampler.interpolate(&clock, 0.125);
            let frame = array::from_fn(|ch| {
                let filtered = self.channels[ch]
                    .output
                    .process(output[ch].clamp(-1.0, 1.0), frequency);
                filtered * wet + original[ch] * dry
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
