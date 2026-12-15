//! kCosmos · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise, ramp,
    reverb::{
        Banks, Clock, PhaseReset, delay_banks, diffuse_five,
        render::{Accumulator, Predelay},
        reset_banks,
    },
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kCosmos",
    "rskcsm",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Filter", 0.5),
        Parameter::new("EarlyRF", 0.5),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

type Frame = [f64; 2];
type Row = [f64; 5];

const LENGTHS: [[usize; 5]; 5] = [
    [857, 1433, 1597, 1789, 1987],
    [373, 883, 1471, 1601, 1973],
    [191, 397, 941, 1483, 1663],
    [149, 227, 593, 1061, 1549],
    [137, 167, 313, 641, 1153],
];

/// The early and late networks traverse the same five stages. Only the late
/// network receives feedback. Left runs by rows and right by reversed columns.
#[derive(Debug)]
struct Reflections(Banks<5>);

impl Default for Reflections {
    fn default() -> Self {
        Self(delay_banks(LENGTHS))
    }
}

impl Reflections {
    fn process(&mut self, mut signal: [Row; 2]) -> [Row; 2] {
        for (channel, stages) in signal.iter_mut().zip(&mut self.0) {
            for (i, stage) in stages.iter_mut().enumerate() {
                if i > 0 {
                    *channel = diffuse_five(*channel);
                }
                for (value, delay) in channel.iter_mut().zip(stage) {
                    *value = delay.process(*value);
                }
            }
        }
        signal
    }
}

fn sum([a, b, c, d, e]: Row) -> f64 {
    (a + b + c + d + e) * 0.0008
}

struct Filter {
    taps: [f64; 71],
    gain: f64,
}

impl Filter {
    fn new(control: f32) -> Self {
        let freq = (f64::from(control) * std::f64::consts::FRAC_PI_2).max(0.5);
        Self {
            taps: std::array::from_fn(|i| {
                if i == 35 {
                    return 1.0;
                }
                let x = (i as f64 - 35.0) * freq;
                x.sin() / x
            }),
            gain: freq.sqrt(),
        }
    }
}

/// The previous reflection was written into the original FIR ring one tick
/// late. Its first nonzero tap was one slot behind that write. Keep ages
/// two through 72, even at the shortest predelay.
#[derive(Debug)]
struct EarlyFilter([Frame; 72]);

impl Default for EarlyFilter {
    fn default() -> Self {
        Self([[0.0; 2]; 72])
    }
}

impl EarlyFilter {
    fn process(&mut self, current: Frame, filter: &Filter) -> Frame {
        let mut result = [0.0; 2];
        for ([l, r], tap) in self.0[1..].iter().zip(&filter.taps) {
            result[0] += l * tap;
            result[1] += r * tap;
        }
        self.0.copy_within(..71, 1);
        self.0[0] = current;
        result.map(|x| x * 0.25 * filter.gain)
    }
}

#[derive(Debug, Default)]
struct Feedback {
    current: [Row; 2],
    previous: [Row; 2],
}

impl Feedback {
    fn excite(&mut self, input: Frame, regen: f64, filter: f32) -> [Row; 2] {
        let gain = if filter < 1.0 {
            regen * 0.5
        } else {
            self.previous = [[0.0; 5]; 2];
            regen
        };
        let send = std::array::from_fn(|ch| {
            std::array::from_fn(|i| input[ch] + (self.current[ch][i] + self.previous[ch][i]) * gain)
        });
        self.previous = self.current;
        send
    }

    fn return_taps(&mut self, taps: [Row; 2]) -> f64 {
        let [mut l, mut r] = taps.map(diffuse_five);
        // Only the first return crosses to the opposite channel.
        std::mem::swap(&mut l[0], &mut r[0]);
        self.current = [l, r];
        let mut level = 0.0;
        for (a, b) in l.into_iter().zip(r) {
            level += a.abs();
            level += b.abs();
        }
        level
    }
}

#[derive(Debug, Default)]
struct Room {
    predelay: Predelay,
    early: Reflections,
    filter: EarlyFilter,
    tail: Reflections,
    feedback: Feedback,
}

// The level detector restarts at each host block. The return taps and
// averaging history continue across blocks, including filter changes.
struct Block {
    predelay: usize,
    filter: Filter,
    tone: f32,
    early_mix: f64,
    regen_max: f64,
    level: f64,
}

impl Room {
    fn reset(&mut self) {
        self.predelay.reset();
        reset_banks(&mut self.early.0);
        reset_banks(&mut self.tail.0);
        self.filter = EarlyFilter::default();
        self.feedback = Feedback::default();
    }

    fn reflect(&mut self, input: Frame, block: &mut Block) -> Frame {
        let delayed = self.predelay.process(input, block.predelay);
        let early = self.early.process(delayed.map(|x| [x; 5])).map(sum);
        let [l, r] = self.filter.process(early, &block.filter);
        let attenuation = (block.level * 1e-5 + l.abs() + r.abs()) * 3e-5;
        let regen = (block.regen_max - attenuation).max(0.0);
        let sends = self.feedback.excite([l, r], regen, block.tone);
        let taps = self.tail.process(sends);
        block.level = self.feedback.return_taps(taps);
        std::array::from_fn(|i| sum(taps[i]) + early[i] * block.early_mix)
    }
}

#[derive(Debug, Default)]
struct State {
    room: Room,
    clock: Accumulator,
    previous: Frame,
    step: f64,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.clock = Accumulator::default();
        self.previous = [0.0; 2];
        self.step = 0.0;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[regen, derez, tone, early, predelay, wet] = params;
        let scale = math::scale(rate);
        let previous_step = self.step;
        let stepped = f64::from(derez) > 0.9999;
        let reset = if stepped {
            PhaseReset::Restart
        } else {
            PhaseReset::Carry
        };
        let desired = f64::from(derez) / scale;
        self.step = if stepped {
            1.0 / f64::from((1.0 / desired) as i32)
        } else {
            let remainder = (scale - 1.0) * 0.0375;
            desired / (2.0 / scale.powf(0.5 - remainder))
        }
        .clamp(0.0005, 1.0);
        let mut block = Block {
            predelay: Predelay::length(predelay, &Clock::legacy(self.step)),
            filter: Filter::new(tone),
            tone,
            early_mix: f64::from(early),
            regen_max: (1.0 - (1.0 - f64::from(regen)).powf(3.0)) * 0.000321,
            level: 0.0,
        };
        let wet = f64::from(wet);
        for (l, r, ramp) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            let step = ramp.between(previous_step, self.step);
            let pair = [dry[0] + self.previous[0], dry[1] + self.previous[1]];
            self.previous = dry;
            if let Some(input) = self.clock.accumulate(pair, step, 1.0, reset) {
                self.clock.push(self.room.reflect(input, &mut block));
            }
            let frame = self.clock.interpolate(1.0, 0.125);
            let output = std::array::from_fn(|ch| frame[ch] * wet + dry[ch] * (1.0 - wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{EarlyFilter, Feedback, Filter, diffuse_five};

    #[test]
    fn early_filter_starts_two_network_ticks_after_an_impulse() {
        let mut history = EarlyFilter::default();
        let filter = Filter {
            taps: [1.0; 71],
            gain: 1.0,
        };
        assert_eq!(history.process([1., -1.], &filter), [0.; 2]);
        assert_eq!(history.process([0.; 2], &filter), [0.; 2]);
        for _ in 2..=72 {
            assert_eq!(history.process([0.; 2], &filter), [0.25, -0.25]);
        }
        assert_eq!(history.process([0.; 2], &filter), [0.; 2]);
    }

    #[test]
    fn only_the_first_return_crosses_channels() {
        let mut feedback = Feedback::default();
        let taps = [1., 2., 3., 4., 5.];
        feedback.return_taps([taps, [0.; 5]]);
        let [left, right] = feedback.excite([0.; 2], 1., 1.);
        let expected = diffuse_five(taps);
        assert_eq!(left[0], 0.);
        assert_eq!(right[0], expected[0]);
        assert_eq!(left[1..], expected[1..]);
        assert_eq!(right[1..], [0.; 4]);
    }
}
