//! Four successive four-line diffusion stages shared by several reverb families.
use super::{Clock, Delay, Resampler};
use std::array;

type Frame = [f64; 2];
type Lines = [[f64; 4]; 2];

pub(crate) fn diffuse([a, b, c, d]: [f64; 4]) -> [f64; 4] {
    [
        a - (b + c + d),
        b - (a + c + d),
        c - (a + b + d),
        d - (a + b + c),
    ]
}

struct Tank {
    delays: [[Delay; 16]; 2],
    active: &'static [usize; 16],
}

impl Tank {
    fn new(presets: &[[usize; 16]]) -> Self {
        let delays = array::from_fn(|_| {
            array::from_fn(|i| Delay::new(presets.iter().map(|p| p[i]).max().unwrap_or_default()))
        });
        Self {
            delays,
            active: &[0; 16],
        }
    }

    fn reset(&mut self) {
        for delay in self.delays.iter_mut().flatten() {
            delay.reset();
        }
        self.active = &[0; 16];
    }

    fn select(&mut self, lengths: &'static [usize; 16]) {
        if self.active != lengths {
            self.reset();
            self.active = lengths;
        }
    }

    /// The speaker rooms traverse rows on the left, columns on the right.
    /// Headphone rooms use the same order on both channels and optionally
    /// switch each delay into an allpass as diffusion increases.
    fn process(
        &mut self,
        input: Frame,
        feedback: Lines,
        gain: f64,
        diffusion: Option<usize>,
        mix: impl Fn([f64; 4]) -> [f64; 4],
    ) -> Lines {
        const ORDER: [usize; 16] = [4, 12, 10, 6, 3, 8, 5, 11, 2, 14, 13, 7, 0, 15, 1, 9];
        let lengths = self.active;
        array::from_fn(|ch| {
            let mut values = [input[ch]; 4];
            for stage in 0..4 {
                if stage > 0 {
                    values = mix(values);
                }
                for (lane, sample) in values.iter_mut().enumerate() {
                    let i = if ch == 1 && diffusion.is_none() {
                        lane * 4 + 3 - stage
                    } else {
                        stage * 4 + lane
                    };
                    let delay = &mut self.delays[ch][i];
                    let incoming = if stage == 0 {
                        feedback[ch][lane] * gain
                    } else {
                        0.0
                    };
                    *sample = if diffusion.is_some_and(|d| d >= ORDER[i]) {
                        let next = if delay.write >= lengths[i] {
                            0
                        } else {
                            delay.write + 1
                        };
                        const GAIN: f64 = 0.6180339887498949;
                        let send = *sample - delay.samples[next] * GAIN + incoming;
                        send * GAIN + delay.push(send, lengths[i])
                    } else {
                        delay.push(*sample + incoming, lengths[i])
                    };
                }
            }
            values
        })
    }
}

const COATS: [[usize; 16]; 17] = [
    [
        65, 124, 83, 180, 200, 291, 108, 189, 73, 410, 479, 310, 11, 928, 23, 654,
    ],
    [
        114, 205, 498, 195, 205, 318, 143, 254, 64, 721, 512, 324, 11, 782, 26, 394,
    ],
    [
        118, 272, 292, 145, 200, 241, 204, 504, 50, 678, 424, 412, 11, 1124, 47, 766,
    ],
    [
        19, 474, 301, 275, 260, 321, 371, 571, 50, 410, 697, 414, 11, 986, 47, 522,
    ],
    [
        112, 387, 452, 289, 173, 476, 321, 593, 73, 343, 829, 91, 11, 1055, 43, 862,
    ],
    [
        60, 368, 295, 272, 210, 284, 326, 830, 125, 236, 737, 486, 11, 1178, 75, 902,
    ],
    [
        73, 311, 472, 251, 134, 509, 393, 591, 124, 1070, 340, 525, 11, 1367, 75, 816,
    ],
    [
        159, 518, 514, 165, 275, 494, 296, 667, 75, 1101, 116, 414, 11, 1261, 79, 998,
    ],
    [
        41, 741, 274, 59, 306, 332, 291, 767, 42, 881, 959, 422, 11, 1237, 45, 958,
    ],
    [
        251, 437, 783, 189, 130, 272, 244, 761, 128, 1190, 320, 491, 11, 1409, 58, 455,
    ],
    [
        316, 510, 1087, 349, 359, 74, 79, 1269, 34, 693, 749, 511, 11, 1751, 93, 403,
    ],
    [
        254, 651, 845, 316, 373, 267, 182, 857, 215, 1535, 1127, 315, 11, 1649, 97, 829,
    ],
    [
        113, 101, 673, 357, 340, 229, 278, 1008, 265, 1890, 155, 267, 11, 2233, 116, 600,
    ],
    [
        218, 1058, 862, 505, 297, 580, 532, 1387, 120, 576, 1409, 473, 11, 1991, 76, 685,
    ],
    [
        78, 760, 982, 528, 445, 1128, 130, 708, 22, 2144, 354, 1169, 11, 2782, 58, 1515,
    ],
    [
        330, 107, 1110, 371, 620, 143, 1014, 1763, 184, 2068, 1406, 595, 11, 2639, 33, 1594,
    ],
    [
        336, 1660, 386, 623, 693, 1079, 891, 1574, 24, 2641, 1239, 775, 11, 3104, 55, 2366,
    ],
];
const STUDIOS: [[usize; 16]; 5] = [
    [
        34, 193, 255, 150, 24, 204, 85, 295, 40, 371, 370, 202, 11, 431, 23, 323,
    ],
    [
        32, 298, 402, 161, 165, 149, 43, 313, 83, 397, 316, 315, 11, 685, 16, 486,
    ],
    [
        23, 357, 305, 186, 104, 255, 163, 147, 56, 480, 317, 107, 11, 704, 26, 543,
    ],
    [
        192, 463, 420, 34, 161, 426, 160, 474, 21, 343, 296, 294, 11, 987, 64, 482,
    ],
    [
        173, 587, 550, 324, 165, 324, 312, 574, 100, 793, 788, 385, 11, 1008, 46, 380,
    ],
];

pub(crate) struct Coat {
    tank: Tank,
    feedback: Lines,
    gain: f64,
}

impl Default for Coat {
    fn default() -> Self {
        Self {
            tank: Tank::new(&COATS),
            feedback: Lines::default(),
            gain: 0.0,
        }
    }
}

impl Coat {
    pub(crate) fn reset(&mut self) {
        self.tank.reset();
        self.feedback = Lines::default();
    }

    pub(crate) fn tune(&mut self, select: f32, regen: f32) {
        self.tank
            .select(&COATS[(f64::from(select) * 16.999) as usize]);
        self.gain = (1.0 - (1.0 - f64::from(regen)).powf(2.0)) * 0.0625;
    }

    pub(crate) fn process(&mut self, input: Frame) -> Frame {
        let lines = self
            .tank
            .process(input, self.feedback, self.gain, None, diffuse);
        self.feedback = lines.map(diffuse);
        lines.map(|[a, b, c, d]| a + b + c + d)
    }
}

#[derive(Default)]
pub(crate) struct Headphones {
    room: Studio,
    noise: crate::noise::Stereo,
}

struct Studio {
    tank: Tank,
    feedback: Lines,
    damped: Lines,
    input: Frame,
    output: Frame,
    sampler: Resampler,
}

impl Default for Studio {
    fn default() -> Self {
        Self {
            tank: Tank::new(&STUDIOS),
            feedback: Lines::default(),
            damped: Lines::default(),
            input: Frame::default(),
            output: Frame::default(),
            sampler: Resampler::default(),
        }
    }
}

fn smooth(value: f64, previous: &mut f64, amount: f64) -> f64 {
    *previous = value * amount + *previous * (1.0 - amount);
    *previous
}

impl Studio {
    fn reflect(&mut self, input: Frame, damping: f64, diffusion: usize, crossfade: f64) -> Frame {
        for (raw, damped) in self
            .feedback
            .iter()
            .flatten()
            .zip(self.damped.iter_mut().flatten())
        {
            smooth(*raw, damped, damping);
        }
        let lines = self
            .tank
            .process(input, self.damped, 0.03125, Some(diffusion), diffuse);
        let steer = lines.map(diffuse);
        self.feedback = array::from_fn(|ch| {
            array::from_fn(|i| steer[ch][i] * (1.0 - crossfade) + steer[1 - ch][i] * crossfade)
        });
        lines.map(|[a, b, c, d]| (a + b + c + d) / 16.0)
    }
}

impl Headphones {
    pub(crate) fn reset(&mut self) {
        let room = &mut self.room;
        room.tank.reset();
        room.feedback = Lines::default();
        room.damped = Lines::default();
        room.input = Frame::default();
        room.output = Frame::default();
        room.sampler = Resampler::default();
        self.noise = crate::noise::Stereo::default();
    }

    pub(crate) fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        studio: usize,
        settings: [f64; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let room = &mut self.room;
        room.tank.select(&STUDIOS[studio]);
        let [diffusion, damping, crossfeed, mix] = settings;
        const CURVE: f64 = 1.618033988749895;
        let diffuse = (diffusion.powf(CURVE) * 16.0) as usize;
        let damping = 1.0 - (1.0 - damping).powf(CURVE);
        let external = damping / crate::math::scale(rate);
        let crossfade = 1.0 - (1.0 - crossfeed).powf(CURVE);
        let wet = mix.powf(CURVE);
        let clock = Clock::fixed(1.0, rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = array::from_fn(|i| smooth(dry[i], &mut room.input[i], external));
            if let Some(frame) = room.sampler.accumulate(input, &clock) {
                let reflected = room.reflect(frame, damping, diffuse, crossfade);
                room.sampler.push(reflected);
            }
            let output = room.sampler.interpolate(&clock, 0.125);
            let mixed = array::from_fn(|i| {
                (smooth(output[i], &mut room.output[i], external) * wet + dry[i] * (1.0 - wet))
                    .clamp(-1.0, 1.0)
            });
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

// WoodenChest and Echojam use a summed reflection. Algebraically it is
// the same matrix as diffuse, but the two forms round differently inside the loop.
pub(crate) fn cross_diffusion(frame: [f64; 4]) -> [f64; 4] {
    let [a, b, c, d] = frame;
    let sum = -(a + b + c + d);
    frame.map(|sample| sample * 2.0 + sum)
}

pub(crate) struct Resonator {
    tank: Tank,
    feedback: Lines,
    sampler: super::render::Accumulator,
    noise: crate::noise::Stereo,
    presets: &'static [[usize; 16]; 17],
}

pub(crate) struct Resonance {
    pub preset: f32,
    pub regen: f64,
    pub rate: f64,
    pub mix: f64,
    pub gain: f64,
}

impl Resonator {
    pub(crate) fn new(presets: &'static [[usize; 16]; 17]) -> Self {
        Self {
            tank: Tank::new(presets),
            feedback: Lines::default(),
            sampler: Default::default(),
            noise: Default::default(),
            presets,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.tank.reset();
        self.feedback = Lines::default();
        self.sampler = Default::default();
        self.noise = Default::default();
    }

    fn cross_feedback(&mut self, input: Frame, regen: f64) -> Frame {
        let [left, right] = self
            .tank
            .process(input, self.feedback, regen, None, cross_diffusion);
        self.feedback = [right, left].map(cross_diffusion);
        [left, right].map(|[a, b, c, d]| (a + b + c + d) * 0.0625)
    }

    fn dual_mono(&mut self, [left, right]: Frame, regen: f64) -> Frame {
        // Both the input and output wiring are reversed in WoodenBox.
        let [a, b] = self
            .tank
            .process([right, left], self.feedback, regen, None, diffuse);
        self.feedback = [a, b].map(diffuse);
        [b, a].map(|[a, b, c, d]| (a + b + c + d) * 0.125)
    }

    pub(crate) fn render<const CROSS: bool>(
        &mut self,
        precision: crate::Precision,
        settings: Resonance,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.tank
            .select(&self.presets[(f64::from(settings.preset) * 16.999) as usize]);
        let period = (1.0 / settings.rate.clamp(0.0001, 1.0)).floor();
        let step = 1.0 / period;
        let trim = 1.0 - step * (period / (period + 1.0));
        let wet = 1.0 - (1.0 - settings.mix).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(input) = self.sampler.accumulate(dry, step, 1.0, false) {
                let response = if CROSS {
                    self.cross_feedback(input, settings.regen)
                } else {
                    self.dual_mono(input, settings.regen)
                };
                self.sampler.push(response);
            }
            let output = self.sampler.interpolate(trim, settings.gain);
            let mixed = array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet));
            [*l, *r] = if CROSS {
                self.noise.output_decorrelated(mixed, precision)
            } else {
                self.noise.output(mixed, precision)
            };
        }
    }
}

pub(crate) fn reflections(
    stages: &mut [[Delay; 4]; 4],
    input: f64,
    feedback: [f64; 4],
    regen: f64,
    mix: impl Fn([f64; 4]) -> [f64; 4],
) -> [f64; 4] {
    let mut values = feedback.map(|sample| input + sample * regen);
    for (i, stage) in stages.iter_mut().enumerate() {
        if i != 0 {
            values = mix(values);
        }
        for (sample, line) in values.iter_mut().zip(stage) {
            *sample = line.process(*sample);
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selecting_the_same_room_preserves_the_tail_but_switching_clears_it() {
        let mut tank = Tank::new(&COATS);
        tank.select(&COATS[0]);
        tank.process([0.25, -0.5], Lines::default(), 0.0, None, diffuse);
        tank.select(&COATS[0]);
        assert_eq!(tank.delays[0][0].samples[1], 0.25);
        assert_eq!(tank.delays[1][3].samples[1], -0.5);
        tank.select(&COATS[1]);
        for delay in tank.delays.iter().flatten() {
            assert_eq!(delay.write, 1);
            assert!(delay.samples.iter().all(|&sample| sample == 0.0));
        }
    }
}
