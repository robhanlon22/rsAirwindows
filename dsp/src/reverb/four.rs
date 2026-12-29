//! Four successive four-line diffusion stages shared by several reverb families.
use super::{Clock, Delay, Resampler};
use crate::{
    ramp::{Controls, Switch},
    resample::WetClock,
};
use std::array;

/// Seventeen delay patterns, numbered from one in the host.
pub const PATTERNS: crate::Menu = crate::Menu::new(&[
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
]);

type Frame = [f64; 2];
pub type Lines = [[f64; 4]; 2];
type Order = [[usize; 4]; 4];

const ROWS: Order = [[0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15]];
const COLUMNS: Order = [[3, 7, 11, 15], [2, 6, 10, 14], [1, 5, 9, 13], [0, 4, 8, 12]];
const SPEAKERS: [Order; 2] = [ROWS, COLUMNS];
const HEADPHONES: [Order; 2] = [ROWS, ROWS];

pub fn diffuse([a, b, c, d]: [f64; 4]) -> [f64; 4] {
    [
        a - (b + c + d),
        b - (a + c + d),
        c - (a + b + d),
        d - (a + b + c),
    ]
}

// Each channel visits every line exactly once per tick, in a different
// order. Keep independent cursors while packing both banks into one pool.
#[derive(Debug, Default, Clone, Copy)]
struct Tap {
    start: usize,
    write: usize,
}

impl Tap {
    #[inline]
    fn push(
        &mut self,
        samples: &mut [f64],
        length: usize,
        elapsed: usize,
        input: f64,
        incoming: f64,
        coefficient: f64,
    ) -> f64 {
        let write = self.write;
        self.write = if write == self.start + length {
            self.start
        } else {
            write + 1
        };
        // A room change only rewinds the heads. Until the first lap has
        // been written, neither read may see the previous room's storage.
        if elapsed < length || elapsed == 0 {
            samples[self.write] = 0.;
        }
        if coefficient != 0. {
            // Feedback enters after subtraction, before storage.
            let send = input - samples[self.write] * coefficient + incoming;
            samples[write] = send;
            send * coefficient + samples[self.write]
        } else {
            samples[write] = input + incoming;
            samples[self.write]
        }
    }
}

#[derive(Debug)]
struct Tank {
    samples: Box<[f64]>,
    taps: [[Tap; 16]; 2],
    active: &'static [usize; 16],
    elapsed: usize,
}

impl Tank {
    fn new(presets: &[[usize; 16]]) -> Self {
        // Switching rooms invalidates the old history. Only the largest
        // complete preset needs to fit, with one wrap slot per line.
        let longest = presets
            .iter()
            .map(|p| p.iter().sum::<usize>())
            .max()
            .unwrap_or_default();
        Self {
            samples: vec![0.; 2 * (longest + 16)].into_boxed_slice(),
            taps: array::from_fn(|ch| {
                array::from_fn(|i| {
                    let start = ch * 16 + i;
                    Tap {
                        start,
                        write: start,
                    }
                })
            }),
            active: &[0; 16],
            elapsed: 0,
        }
    }

    fn reset(&mut self) {
        self.select(&[0; 16]);
        self.elapsed = 0;
    }

    fn select(&mut self, lengths: &'static [usize; 16]) {
        if self.active != lengths {
            let mut start = 0;
            for channel in &mut self.taps {
                for (tap, &length) in channel.iter_mut().zip(lengths) {
                    *tap = Tap {
                        start,
                        write: start,
                    };
                    start += length + 1;
                }
            }
            debug_assert!(start <= self.samples.len());
            self.elapsed = 0;
            self.active = lengths;
        }
    }

    fn speakers(
        &mut self,
        input: Frame,
        feedback: Lines,
        gain: f64,
        mix: impl Fn([f64; 4]) -> [f64; 4],
    ) -> Lines {
        let sends = feedback.map(|row| row.map(|value| value * gain));
        self.traverse(&SPEAKERS, input, sends, mix, |_| 0.)
    }

    fn allpass_speakers(&mut self, input: Frame, sends: Lines) -> Lines {
        self.traverse(&SPEAKERS, input, sends, diffuse, |_| 0.6180339887498949)
    }

    fn headphones(
        &mut self,
        input: Frame,
        feedback: Lines,
        diffusion: usize,
        switches: &mut [Switch; 16],
    ) -> Lines {
        // The first allpass is active even at the minimum diffusion setting.
        const THRESHOLD: [usize; 16] = [4, 12, 10, 6, 3, 8, 5, 11, 2, 14, 13, 7, 0, 15, 1, 9];
        let sends = feedback.map(|row| row.map(|value| value * 0.03125));
        // One update per stereo pair on the half-rate tank clock.
        let gains: [_; 16] = array::from_fn(|i| {
            switches[i].advance(diffusion >= THRESHOLD[i], WetClock::BASE * 0.5)
                * 0.6180339887498949
        });
        self.traverse(&HEADPHONES, input, sends, diffuse, |i| gains[i])
    }

    fn traverse(
        &mut self,
        layout: &[Order; 2],
        input: Frame,
        sends: Lines,
        mix: impl Fn([f64; 4]) -> [f64; 4],
        allpass: impl Fn(usize) -> f64,
    ) -> Lines {
        // Each tap advances exactly once per tick. A room switch only
        // rewinds the cursors, so its cost is independent of the room size.
        let elapsed = self.elapsed;
        self.elapsed = self.elapsed.saturating_add(1);
        array::from_fn(|ch| {
            let mut values = [input[ch]; 4];
            for (stage, taps) in layout[ch].iter().enumerate() {
                if stage != 0 {
                    values = mix(values);
                }
                for (lane, &tap) in taps.iter().enumerate() {
                    let incoming = if stage == 0 { sends[ch][lane] } else { 0.0 };
                    values[lane] = self.taps[ch][tap].push(
                        &mut self.samples,
                        self.active[tap],
                        elapsed,
                        values[lane],
                        incoming,
                        allpass(tap),
                    );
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

#[derive(Debug)]
pub struct Coat {
    pattern: Pattern,
    tank: Tank,
    feedback: Lines,
    gain: f64,
}

impl Default for Coat {
    fn default() -> Self {
        Self {
            pattern: Default::default(),
            tank: Tank::new(&COATS),
            feedback: Lines::default(),
            gain: 0.0,
        }
    }
}

impl Coat {
    pub fn reset(&mut self) {
        self.pattern = Default::default();
        self.tank.reset();
        self.feedback = Lines::default();
    }

    pub fn invalidate(&mut self) {
        let active = self.tank.active;
        self.tank.reset();
        self.tank.select(active);
        self.feedback = Lines::default();
    }

    pub fn regeneration(&mut self, regen: f32) {
        self.gain = (1.0 - (1.0 - f64::from(regen)).powf(2.0)) * 0.0625;
    }

    pub fn select(&mut self, preset: f32, rate: f64) -> (bool, f64) {
        let result = self.pattern.coat(&mut self.tank, preset, rate);
        if result.0 {
            self.feedback = Lines::default();
        }
        result
    }

    pub fn process(&mut self, input: Frame) -> Frame {
        let lines = self.tank.speakers(input, self.feedback, self.gain, diffuse);
        // Unity Regen sustains the impulse response. Flush tiny returns
        // at lower gains before a fading echo reaches subnormal range.
        self.feedback = lines.map(|row| diffuse(row).map(crate::noise::flush_tiny));
        lines.map(|[a, b, c, d]| a + b + c + d)
    }
}

/// ClearCoat and CloudCoat smooth the first return before both the feedback
/// matrix and output sum. A preset change resets the delays alone.
#[derive(Debug)]
pub struct CoatReflections {
    pattern: Pattern,
    tank: Tank,
    previous: Frame,
}

impl Default for CoatReflections {
    fn default() -> Self {
        Self {
            pattern: Default::default(),
            tank: Tank::new(&COATS),
            previous: Frame::default(),
        }
    }
}

impl CoatReflections {
    pub fn reset(&mut self) {
        self.pattern = Default::default();
        self.tank.reset();
        self.previous = Frame::default();
    }

    pub fn select(&mut self, preset: f32, rate: f64) -> (bool, f64) {
        let result = self.pattern.coat(&mut self.tank, preset, rate);
        if result.0 {
            self.previous = Frame::default();
        }
        result
    }

    pub fn delays(&mut self, input: Frame, feedback: Lines, gain: f64) -> (Frame, Lines) {
        let lines = self.tank.speakers(input, feedback, gain, diffuse);
        self.returns(lines)
    }

    pub fn allpasses(&mut self, input: Frame, sends: Lines) -> (Frame, Lines) {
        let lines = self.tank.allpass_speakers(input, sends);
        self.returns(lines)
    }

    fn returns(&mut self, mut lines: Lines) -> (Frame, Lines) {
        for (row, previous) in lines.iter_mut().zip(&mut self.previous) {
            let first = row[0];
            row[0] = (first + first + first + *previous) * 0.25;
            *previous = first;
        }
        let output = lines.map(|[a, b, c, d]| ((a + b + c + d) / 8.0).clamp(-1.0, 1.0));
        (output, lines.map(diffuse))
    }
}

#[derive(Debug, Default)]
pub struct Headphones {
    room: Studio,
    pattern: Pattern,
    controls: crate::ramp::Control,
    noise: crate::noise::Stereo,
}

#[derive(Debug)]
struct Studio {
    tank: Tank,
    feedback: Lines,
    damped: Lines,
    switches: [Switch; 16],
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
            switches: Default::default(),
            input: Frame::default(),
            output: Frame::default(),
            sampler: Resampler::default(),
        }
    }
}

fn smooth(value: f64, previous: &mut f64, amount: f64) -> f64 {
    *previous = crate::math::one_pole(*previous, value, amount);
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
            .headphones(input, self.damped, diffusion, &mut self.switches);
        let steer = lines.map(diffuse);
        self.feedback = array::from_fn(|ch| {
            array::from_fn(|i| steer[ch][i] * (1.0 - crossfade) + steer[1 - ch][i] * crossfade)
        });
        lines.map(|[a, b, c, d]| (a + b + c + d) / 16.0)
    }
}

impl Headphones {
    fn clear(&mut self) {
        let room = &mut self.room;
        room.tank.reset();
        room.feedback = Lines::default();
        room.damped = Lines::default();
        room.input = Frame::default();
        room.output = Frame::default();
        room.sampler = Resampler::default();
    }
    pub fn reset(&mut self) {
        self.clear();
        self.room.switches = Default::default();
        self.pattern = Default::default();
        self.controls = Default::default();
        self.noise = Default::default();
    }

    pub fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        studio: usize,
        settings: [f64; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const CURVE: f64 = std::f64::consts::GOLDEN_RATIO;
        let [diffusion, damping, crossfeed] = settings;
        let diffuse = (diffusion.powf(CURVE) * 16.0) as usize;
        let damping = 1.0 - (1.0 - damping).powf(CURVE);
        let crossfade = 1.0 - (1.0 - crossfeed).powf(CURVE);
        let clock = Clock::fixed(1.);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (change, level) = self.pattern.advance(studio, rate);
            if change {
                self.clear();
                self.room.tank.select(&STUDIOS[studio]);
            }
            let crossfade = self.controls.at_rate(crossfade, rate);
            let frame = dry;
            let room = &mut self.room;
            let input = array::from_fn(|i| smooth(frame[i], &mut room.input[i], damping));
            if let Some(frame) = room.sampler.accumulate(input, &clock) {
                let reflected = room.reflect(frame, damping, diffuse, crossfade);
                room.sampler.push(reflected);
            }
            let output = room.sampler.interpolate(&clock, 0.125);
            let mixed = array::from_fn(|i| smooth(output[i], &mut room.output[i], damping) * level);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

// WoodenChest and Echojam use a summed reflection. Algebraically it is
// the same matrix as diffuse, but the two forms round differently inside the loop.
pub fn cross_diffusion(frame: [f64; 4]) -> [f64; 4] {
    let [a, b, c, d] = frame;
    let sum = -(a + b + c + d);
    frame.map(|sample| sample * 2.0 + sum)
}

/// Feedback wiring for the preset resonators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Feedback {
    DualMono,
    Cross,
    SustainingCross,
}

/// A pattern owns its delay contents. Close just the return over a
/// millisecond before rewinding, and reverse if the request goes away.
#[derive(Debug, Default)]
struct Pattern {
    selected: Option<usize>,
    level: Switch,
}
impl Pattern {
    fn coat(&mut self, tank: &mut Tank, preset: f32, rate: f64) -> (bool, f64) {
        let index = PATTERNS.index(preset);
        // Two milliseconds each way for these near-unity feedback paths.
        let (change, level) = self.advance(index, 2. * rate);
        if change {
            tank.select(&COATS[index]);
        }
        (change, level)
    }
    fn advance(&mut self, index: usize, rate: f64) -> (bool, f64) {
        let first = self.selected.is_none();
        let stable = self.selected == Some(index);
        let gain = self.level.advance(first || stable, rate * 0.5);
        let change = first || (!stable && gain == 0.);
        if change {
            self.selected = Some(index);
        }
        (change, gain)
    }
}

#[derive(Debug)]
pub struct Resonator {
    pattern: Pattern,
    controls: Controls<2>,
    tank: Tank,
    feedback: Lines,
    sampler: super::render::Accumulator,
    noise: crate::noise::Stereo,
    presets: &'static [[usize; 16]; 17],
}

#[derive(Debug, Clone, Copy)]
pub struct Resonance {
    pub preset: f32,
    pub regen: f64,
    pub host_rate: f64,
    pub speed: f64,
    pub gain: f64,
}

impl Resonator {
    pub fn new(presets: &'static [[usize; 16]; 17]) -> Self {
        Self {
            tank: Tank::new(presets),
            controls: Default::default(),
            pattern: Default::default(),
            feedback: Lines::default(),
            sampler: Default::default(),
            noise: Default::default(),
            presets,
        }
    }

    pub fn reset(&mut self) {
        self.tank.reset();
        self.feedback = Lines::default();
        self.sampler = Default::default();
        self.controls = Default::default();
        self.pattern = Default::default();
        self.noise = Default::default();
    }

    fn cross_feedback(&mut self, input: Frame, regen: f64, sustaining: bool) -> Frame {
        let [left, right] = self
            .tank
            .speakers(input, self.feedback, regen, cross_diffusion);
        self.feedback = [right, left].map(cross_diffusion);
        if sustaining {
            self.feedback = self.feedback.map(|row| row.map(crate::noise::flush_tiny));
        }
        [left, right].map(|[a, b, c, d]| (a + b + c + d) * 0.0625)
    }

    fn dual_mono(&mut self, [left, right]: Frame, regen: f64) -> Frame {
        // Both the input and output wiring are reversed in WoodenBox.
        let [a, b] = self
            .tank
            .speakers([right, left], self.feedback, regen, diffuse);
        self.feedback = [a, b].map(diffuse);
        [b, a].map(|[a, b, c, d]| (a + b + c + d) * 0.125)
    }

    #[inline]
    pub fn render(
        &mut self,
        feedback: Feedback,
        precision: crate::Precision,
        settings: Resonance,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let index = PATTERNS.index(settings.preset);
        let rate = settings.host_rate;
        // Echojam already includes the host rate in its speed exponent.
        // Preserve the fractional carry when a speed edit interrupts a sum.
        let capture_rate = if feedback == Feedback::SustainingCross {
            44_100.
        } else {
            rate
        };
        let period = (1. / settings.speed.clamp(0.0001, 1.)).floor();
        let step = 1. / period;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (change, level) = self.pattern.advance(index, rate);
            if change {
                self.tank.select(&self.presets[index]);
                self.sampler = Default::default();
                self.feedback = Lines::default();
            }
            let [speed, regen] = self.controls.follow([step, settings.regen], rate);
            // At unity regeneration the four reflections multiply DC by
            // sixteen, exactly cancelling Echojam's 1/16 return gain.
            // Keep input noise out of that loop even before Regen rises.
            let sustaining = feedback == Feedback::SustainingCross;
            let source = if sustaining {
                [*l, *r].map(crate::noise::flush_tiny)
            } else {
                dry
            };
            if let Some(input) = self.sampler.integrate(source, speed, capture_rate) {
                let response = match feedback {
                    Feedback::DualMono => self.dual_mono(input, regen),
                    Feedback::Cross | Feedback::SustainingCross => {
                        self.cross_feedback(input, regen, sustaining)
                    }
                };
                self.sampler.push(response);
            }
            let output = self.sampler.interpolate(1., settings.gain);
            let mixed = output.map(|x| x * level);
            [*l, *r] = if feedback != Feedback::DualMono {
                self.noise.output_decorrelated(mixed, precision)
            } else {
                self.noise.output(mixed, precision)
            };
        }
    }
}

pub fn reflections(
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
    fn closing_cans_damping_releases_the_output_instead_of_holding_dc() {
        for precision in [crate::Precision::Double, crate::Precision::Single] {
            let mut room = Headphones::default();
            let mut left = [0.0; 256];
            let mut right = left;
            let mut render = |damping, left: &mut [f64], right: &mut [f64]| {
                room.render(precision, 44_100.0, 4, [1.0, damping, 1.0], left, right);
            };
            for _ in 0..2 {
                left = array::from_fn(|i| 0.5 * (i as f64 * 0.024).sin());
                right = left.map(|sample| -0.75 * sample);
                render(1.0, &mut left, &mut right);
            }
            let last = left[255];
            assert!(last.abs() > 0.1);
            for block in 0..16 {
                left.fill(0.0);
                right.fill(0.0);
                render(0.0, &mut left, &mut right);
                if block == 0 {
                    assert!((left[0] - last).abs() < 0.01);
                }
            }
            let peak = left
                .into_iter()
                .chain(right)
                .map(f64::abs)
                .fold(0.0, f64::max);
            assert!(peak < 1e-8, "{precision:?} tail {peak}");
        }
    }

    #[test]
    fn right_channel_enters_columns_for_speakers_and_rows_for_headphones() {
        let mut tank = Tank::new(&STUDIOS);
        tank.select(&STUDIOS[0]);
        tank.speakers([0.0, 1.0], Lines::default(), 0.0, diffuse);
        assert_eq!(
            tank.taps[1].map(|tap| tank.samples[tap.start]),
            [
                0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0., 1.
            ]
        );

        for diffusion in [0, 8, 16] {
            tank.reset();
            tank.select(&STUDIOS[0]);
            tank.headphones(
                [1.0; 2],
                Lines::default(),
                diffusion,
                &mut Default::default(),
            );
            for (left, right) in tank.taps[0].iter().zip(&tank.taps[1]) {
                assert_eq!(tank.samples[left.start], tank.samples[right.start]);
            }
            for tap in &tank.taps[1][..4] {
                assert_eq!(tank.samples[tap.start], 1.0);
            }
        }
    }

    #[test]
    fn room_storage_is_bounded_by_the_largest_whole_pattern() {
        const ROOMS: [[usize; 16]; 2] = [
            [100, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 100],
        ];
        let mut tank = Tank::new(&ROOMS);
        assert_eq!(tank.samples.len(), 2 * (100 + 15 + 16));
        for room in ROOMS.iter().cycle().take(5) {
            tank.samples.fill(f64::NAN);
            tank.select(room);
            for _ in 0..240 {
                assert_eq!(
                    tank.speakers([0.; 2], Lines::default(), 1., diffuse),
                    Lines::default()
                );
            }
        }
    }

    #[test]
    fn switching_rooms_does_not_scan_the_delay_storage_or_replay_stale_samples() {
        let mut tank = Tank::new(&COATS);
        tank.select(&COATS[0]);
        tank.samples.fill(f64::NAN);
        let stale = tank.samples.len() - 1;
        tank.select(&COATS[1]);
        // No bulk clear, even when a host switches presets every sample.
        assert!(tank.samples[stale].is_nan());
        let mut fresh = Tank::new(&COATS);
        fresh.select(&COATS[1]);
        for i in 0..2_000 {
            let input = if i == 0 { [0.25, -0.5] } else { [0.0; 2] };
            tank.select(&COATS[1]); // Selecting again must preserve the tail.
            let render = |tank: &mut Tank| {
                tank.headphones(input, Lines::default(), 8, &mut Default::default())
            };
            assert_eq!(render(&mut tank), render(&mut fresh), "tick {i}");
        }
        tank.reset();
        tank.select(&COATS[0]);
        for _ in 0..2_000 {
            assert_eq!(
                tank.speakers([0.0; 2], Lines::default(), 0.0, diffuse),
                Lines::default()
            );
        }
    }
}
