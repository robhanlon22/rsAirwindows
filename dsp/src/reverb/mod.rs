//! Airwindows reverb networks with stereo delay matrices.
//!
//! In the speaker layout, the left channel traverses rows and the right
//! channel traverses columns from right to left. Headphones use rows for both.

pub mod ambience;
mod delay;
pub mod four;
pub mod galactic;
pub mod hall;
mod history;
mod retime;
pub use retime::RoomTap;
pub mod infinity;
pub mod matrix;
pub mod modulated;
pub mod mv;
pub mod render;
pub mod stage;
mod tone;
pub mod ultralight;
pub mod verbity;
pub mod wide;

use std::array;

/// Bound exceptional peaks before a predelay can replay them into the room.
/// Leave 18 dB of linear headroom and keep the direct signal independent.
#[inline]
fn room_send(input: [f64; 2]) -> [f64; 2] {
    input.map(|x| crate::clip::soft_limit(x, 8.))
}

/// Rooms that count host samples still need the original mix law and
/// smooth return levels. Keep one dry copy on the stack, without passing
/// either signal through a rate converter or its lookahead.
#[derive(Debug, Default)]
pub struct NativeReturn<T, Law> {
    tank: T,
    levels: crate::ramp::Controls<2>,
    law: std::marker::PhantomData<Law>,
}

impl<T, Law, const N: usize> crate::Kernel<N> for NativeReturn<T, Law>
where
    T: crate::Kernel<N>,
    Law: crate::resample::Balance<N> + Default,
{
    fn prepared(clock: crate::Preparation) -> Self {
        Self {
            tank: T::prepared(clock),
            levels: Default::default(),
            law: std::marker::PhantomData,
        }
    }

    fn reset(&mut self) {
        self.tank.reset();
        self.levels = Default::default();
    }

    fn render(
        &mut self,
        _: crate::Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const BLOCK: usize = 64;
        let gains = Law::gains(params);
        for (l, r) in left.chunks_mut(BLOCK).zip(right.chunks_mut(BLOCK)) {
            let mut dry = [[0.; 2]; BLOCK];
            for ((&a, &b), frame) in l.iter().zip(&*r).zip(&mut dry) {
                *frame = [a, b];
            }
            // Keep feedback at full precision before mixing, including on
            // the float bus. The host rounds only the completed output.
            self.tank
                .render(crate::Precision::Double, rate, params, l, r);
            for ((l, r), [a, b]) in l.iter_mut().zip(r).zip(dry) {
                let [wet, direct] = self.levels.follow(gains, rate);
                *l = a * direct + *l * wet;
                *r = b * direct + *r * wet;
            }
        }
    }
}

/// In the six-control rooms, D scales the audible early reflections.
/// Move it on the design timeline, before the room's own subdivisions.
/// The host wet/dry ramps apply to the complete return separately.
pub type EarlyReturn<T> =
    crate::resample::Ramped<crate::ramp::Continuous<T, 6, 0b1000>, 6, crate::resample::Linear<5>>;

/// Output bound after the return and direct signal are combined.
#[derive(Debug, Default)]
pub struct Ceiling<const MAX: u8>;
impl<const N: usize, const MAX: u8> crate::resample::Direct<N> for Ceiling<MAX> {
    fn direct(input: [f64; 2], _: &[f32; N]) -> [f64; 2] {
        input
    }
    fn finish(output: [f64; 2]) -> [f64; 2] {
        let limit = f64::from(MAX);
        output.map(|x| x.clamp(-limit, limit))
    }
}

/// Reduce the direct gain by a power of the remaining mix.
#[derive(Debug, Default)]
pub struct Depth<const MIX: usize, const EXP: u8 = 2>;
impl<const N: usize, const MIX: usize, const EXP: u8> crate::resample::Balance<N>
    for Depth<MIX, EXP>
{
    fn gains(params: &[f32; N]) -> [f64; 2] {
        const {
            assert!(MIX < N);
        }
        let dry = (1. - f64::from(params[MIX])).powf(f64::from(EXP));
        [1. - dry, dry]
    }
}

/// MatrixVerb and Reverb fade the send inside the tank. Their returned
/// tail continues at unity after a move to fully dry.
#[derive(Debug)]
pub struct SendGain<const MIX: usize>;
impl<const N: usize, const MIX: usize> crate::resample::Balance<N> for SendGain<MIX> {
    fn gains(params: &[f32; N]) -> [f64; 2] {
        const {
            assert!(MIX < N);
        }
        [1., 1. - f64::from(params[MIX])]
    }
}

/// Unity at the midpoint, with a squared send below it. Keep the
/// dry attenuation linear above the midpoint.
#[derive(Debug)]
pub struct Squared<const MIX: usize>;
impl<const N: usize, const MIX: usize> crate::resample::Balance<N> for Squared<MIX> {
    fn gains(params: &[f32; N]) -> [f64; 2] {
        let [wet, dry] = crate::resample::Linear::<MIX, true>::gains(params);
        [wet * wet, dry]
    }
}

pub use delay::{Delay, ReverseAllpass, StereoDelay, reverse_index};
pub(crate) use history::CompensatedDelay;
pub use history::{RoomHistory, VariableDelay};

/// Delay lengths for stages A through Z in MV, PocketVerbs and NonlinearSpace.
pub const STAGE_DELAYS: [usize; 26] = [
    7573, 7307, 7177, 6907, 6779, 6521, 5981, 5563, 5297, 4903, 4759, 4489, 4391, 4229, 4153, 3989,
    3659, 3407, 3251, 2999, 2917, 2749, 2503, 2423, 2146, 2088,
];

pub type Banks<const N: usize> = [[[Delay; N]; N]; 2];

pub fn stereo_layout<const N: usize>(lengths: [[usize; N]; N]) -> [[[usize; N]; N]; 2] {
    let right = array::from_fn(|stage| array::from_fn(|tap| lengths[tap][N - 1 - stage]));
    [lengths, right]
}

pub fn delay_banks<const N: usize>(lengths: [[usize; N]; N]) -> Banks<N> {
    stereo_layout(lengths).map(|bank| bank.map(|row| row.map(Delay::new)))
}

pub fn reset_banks<const N: usize>(banks: &mut Banks<N>) {
    for delay in banks.iter_mut().flatten().flatten() {
        delay.reset();
    }
}

// Keep the original order of additions. Subtracting each tap from one shared
// sum would change rounding on every pass through the feedback network.
#[inline]
pub fn diffuse_three([a, b, c]: [f64; 3]) -> [f64; 3] {
    [(b + c) * -2.0 + a, (a + c) * -2.0 + b, (a + b) * -2.0 + c]
}

/// Keep the order of the four additions in each row. Sharing a
/// total sum changes rounding on every trip around a feedback loop.
#[inline]
pub fn diffuse_five([a, b, c, d, e]: [f64; 5]) -> [f64; 5] {
    [
        a * 3.0 - (b + c + d + e) * 2.0,
        b * 3.0 - (a + c + d + e) * 2.0,
        c * 3.0 - (a + b + d + e) * 2.0,
        d * 3.0 - (a + b + c + e) * 2.0,
        e * 3.0 - (a + b + c + d) * 2.0,
    ]
}

#[inline]
pub fn diffuse_six([a, b, c, d, e, f]: [f64; 6]) -> [f64; 6] {
    [
        a * 2.0 - (b + c + d + e + f),
        b * 2.0 - (a + c + d + e + f),
        c * 2.0 - (a + b + d + e + f),
        d * 2.0 - (a + b + c + e + f),
        e * 2.0 - (a + b + c + d + f),
        f * 2.0 - (a + b + c + d + e),
    ]
}

/// Treatment of the opposite channel's previous first tap.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum FirstTap {
    Signed,
    Rectified,
}

/// Six diffusion stages with cross-channel feedback. Each tap owns a cursor,
/// so the two right-channel delays ZA and ZB advance independently.
#[derive(Debug)]
pub struct Tail {
    delays: Banks<6>,
    feedback: [[f64; 6]; 2],
}

impl Tail {
    pub fn new(lengths: [[usize; 6]; 6]) -> Self {
        Self {
            delays: delay_banks(lengths),
            feedback: [[0.0; 6]; 2],
        }
    }

    pub fn reset(&mut self) {
        reset_banks(&mut self.delays);
        self.feedback = [[0.0; 6]; 2];
    }

    pub fn process(
        &mut self,
        input: [f64; 2],
        regen: f64,
        gain: f64,
        first_tap: FirstTap,
    ) -> [f64; 2] {
        let previous = self.feedback;
        let mut output = [0.0; 2];
        for (ch, stages) in self.delays.iter_mut().enumerate() {
            // The first feedback tap wraps around to the last input.
            let mut values = array::from_fn(|i| input[ch] + previous[ch][(i + 1) % 6] * regen);
            for (stage, taps) in stages.iter_mut().enumerate() {
                if stage != 0 {
                    values = diffuse_six(values);
                }
                for (sample, delay) in values.iter_mut().zip(taps) {
                    *sample = delay.process(*sample);
                }
            }
            let [a, b, c, d, e, f] = values;
            output[ch] = (a + b + c + d + e + f) * gain;
            let other = 1 - ch;
            let mut feedback = diffuse_six(values);
            let old = previous[other][0];
            let average = match first_tap {
                FirstTap::Signed => old,
                FirstTap::Rectified => old.abs(),
            };
            let first = feedback[0];
            feedback[0] = (first + first + first + average) * 0.25;
            self.feedback[other] = feedback;
        }
        output
    }
}

/// The three-tap mix and its matching output level.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Diffusion {
    Difference,
    Householder,
}

impl Diffusion {
    fn mix(self, [a, b, c]: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Difference => [(b + c) - a, (a + c) - b, (a + b) - c],
            Self::Householder => diffuse_three([a, b, c]),
        }
    }

    fn gain(self) -> f64 {
        match self {
            Self::Difference => 0.125,
            Self::Householder => 0.03125,
        }
    }
}

/// A fixed reflection network with N parallel taps and REST further
/// diffusion stages. Only the input row records identical samples. After
/// the first mix each tap has its own signal, cursor and delay line.
#[derive(Debug)]
pub struct EarlyLines<const N: usize, const REST: usize> {
    source: [Delay; 2],
    first: [[usize; N]; 2],
    stages: [[[Delay; N]; REST]; 2],
}

impl<const N: usize, const REST: usize> EarlyLines<N, REST> {
    pub fn new(lengths: [[usize; N]; N]) -> Self {
        const { assert!(N == REST + 1) }
        let layout = stereo_layout(lengths);
        let first = layout.map(|rows| rows[0]);
        Self {
            source: first.map(|lengths| Delay::new(lengths.into_iter().max().unwrap_or_default())),
            first,
            stages: layout.map(|rows| array::from_fn(|i| rows[i + 1].map(Delay::new))),
        }
    }
    pub fn reset(&mut self) {
        for line in self
            .source
            .iter_mut()
            .chain(self.stages.iter_mut().flatten().flatten())
        {
            line.reset();
        }
    }
    #[inline]
    pub fn process(
        &mut self,
        input: [f64; 2],
        mix: impl Fn([f64; N]) -> [f64; N],
    ) -> [[f64; N]; 2] {
        let first = self.first;
        self.render(input, mix, |ch, row, i, line| {
            if row == 0 {
                line.at_age(first[ch][i] + 1)
            } else {
                line.samples[line.write]
            }
        })
    }

    #[inline]
    fn render(
        &mut self,
        input: [f64; 2],
        mix: impl Fn([f64; N]) -> [f64; N],
        mut read: impl FnMut(usize, usize, usize, &mut Delay) -> f64,
    ) -> [[f64; N]; 2] {
        array::from_fn(|ch| {
            let line = &mut self.source[ch];
            line.record(input[ch]);
            let mut taps = array::from_fn(|i| read(ch, 0, i, line));
            for (row, stage) in self.stages[ch].iter_mut().enumerate() {
                taps = mix(taps);
                for (i, line) in stage.iter_mut().enumerate() {
                    line.record(taps[i]);
                    taps[i] = read(ch, row + 1, i, line);
                }
            }
            taps
        })
    }
}

/// Fixed early reflections use the full length of every line.
#[derive(Debug)]
pub struct Early {
    lines: EarlyLines<3, 2>,
    diffusion: Diffusion,
}

impl Early {
    pub fn fixed(lengths: [[usize; 3]; 3], diffusion: Diffusion) -> Self {
        Self {
            lines: EarlyLines::new(lengths),
            diffusion,
        }
    }

    pub fn reset(&mut self) {
        self.lines.reset();
    }

    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        let gain = self.diffusion.gain();
        self.sum(input).map(|sample| sample * gain)
    }

    /// Sum the three final taps before room-specific output scaling.
    pub fn sum(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.lines
            .process(input, |x| self.diffusion.mix(x))
            .map(|[a, b, c]| a + b + c)
    }
}

/// Each position selects a group of nine sorted taps.
#[derive(Debug)]
struct RoomPositions([usize; 36]);

impl RoomPositions {
    fn new(late: [[usize; 6]; 6]) -> Self {
        let mut positions = array::from_fn(|i| late[i / 6][i % 6]);
        positions.sort_unstable();
        Self(positions)
    }

    fn index(position: f32) -> usize {
        // Nine consecutive taps must fit, even at the far end of the room.
        (f64::from(position.clamp(0.0, 1.0)) * 27.0) as usize
    }

    fn at(&self, start: usize) -> [[usize; 3]; 3] {
        let [g, h, d, a, e, i, f, b, c] = array::from_fn(|j| self.0[start + j]);
        [[a, b, c], [d, e, f], [g, h, i]]
    }
}

// Each left tap also appears once in the transposed right matrix.
// Both sides see the same lengths and rate on exactly the same ticks.
// Share the head movement, never the signal or its delay history.
#[derive(Debug, Clone, Copy)]
struct EarlyTap(usize, usize, f64);

impl EarlyTap {
    fn advance(head: &mut crate::ramp::Crossfade<usize>, length: usize, rate: f64) -> Self {
        let (a, b, mix) = head.advance(length, rate);
        Self(a, b, mix)
    }

    #[inline]
    fn read(self, line: &mut Delay) -> f64 {
        let Self(a, b, mix) = self;
        let current = line.at_age(a + 1);
        if a == b {
            current
        } else {
            current * (1. - mix) + line.at_age(b + 1) * mix
        }
    }
}

/// The listener moves through nine consecutive lengths in the sorted
/// late-delay matrix. The left and right stages visit them in different orders.
#[derive(Debug)]
pub struct PositionedEarly {
    lines: EarlyLines<3, 2>,
    heads: [[crate::ramp::Crossfade<usize>; 3]; 3],
    lengths: [[usize; 3]; 3],
    positions: RoomPositions,
    index: usize,
}

impl PositionedEarly {
    pub fn new(late: [[usize; 6]; 6]) -> Self {
        let positions = RoomPositions::new(late);
        // Every tap reaches its maximum at the far end of the sorted map.
        let index = RoomPositions::index(1.0);
        let lengths = positions.at(index);
        Self {
            lines: EarlyLines::new(lengths),
            heads: Default::default(),
            lengths,
            positions,
            index,
        }
    }

    pub fn set_position(&mut self, position: f32) {
        let index = RoomPositions::index(position);
        if self.index != index {
            self.index = index;
            self.lengths = self.positions.at(index);
        }
    }

    pub fn reset(&mut self) {
        self.heads = Default::default();
        self.lines.reset();
    }

    fn taps(&mut self, input: [f64; 2], rate: f64) -> [[f64; 3]; 2] {
        let mut right = [[EarlyTap(0, 0, 0.); 3]; 3];
        self.lines.render(input, diffuse_three, |ch, row, i, line| {
            let tap = if ch == 0 {
                let current =
                    EarlyTap::advance(&mut self.heads[row][i], self.lengths[row][i], rate);
                right[2 - i][row] = current;
                current
            } else {
                right[row][i]
            };
            tap.read(line)
        })
    }

    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.taps(input, 22_050.)
            .map(|[a, b, c]| (a + b + c) * 0.03125)
    }

    /// kWoodRoom listens to the first reflection after a final diffusion.
    pub fn first_reflection(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.first_at(input, 22_050.)
    }

    fn first_at(&mut self, input: [f64; 2], rate: f64) -> [f64; 2] {
        self.taps(input, rate)
            .map(|taps| diffuse_three(taps)[0] * -0.0625)
    }
}

/// How a downsampled clock starts the next period after crossing a boundary.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum PhaseReset {
    Restart,
    Carry,
}

impl PhaseReset {
    fn next(self, phase: f64, limit: f64) -> f64 {
        match self {
            Self::Restart => 0.0,
            Self::Carry => phase - limit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Sampling {
    Continuous,
    Stepped,
    Legacy,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    pub step: f64,
    trim: f64,
    mode: Sampling,
}

impl Clock {
    pub fn trim(&self) -> f64 {
        self.trim
    }
    pub fn phase_reset(&self) -> PhaseReset {
        match self.mode {
            Sampling::Continuous => PhaseReset::Carry,
            Sampling::Stepped | Sampling::Legacy => PhaseReset::Restart,
        }
    }

    pub fn fixed(control: f32) -> Self {
        // Clamp before division. Otherwise -0.0 selects a one-tick
        // period while +0.0 selects the longest possible period.
        let period = (1. / f64::from(control).clamp(0.0005, 1.)).floor();
        Self::legacy(1. / period)
    }

    /// Earlier reverbs use a fixed step without input or output averaging.
    pub fn legacy(step: f64) -> Self {
        Self {
            step,
            trim: 1.0,
            mode: Sampling::Legacy,
        }
    }

    /// The left half of a rate control snaps to integer subdivisions. Its right
    /// half is continuous. Both subdivisions belong to the original
    /// 44.1 kHz grid. Convert the wet path only at the outer boundary.
    pub fn room(control: f32) -> Self {
        Self::reduction(control, true, |x| x)
    }

    pub fn filter(control: f32) -> Self {
        Self::reduction(control, false, |x| x)
    }

    /// DeBez uses the same two clock modes as the room filter,
    /// with a cubic control before division.
    pub fn capture(control: f32) -> Self {
        Self::reduction(control, false, |x| x.powf(3.))
    }

    pub fn advance(&self, phase: &mut f64) -> bool {
        *phase += self.step;
        if *phase <= 1. {
            return false;
        }
        *phase = self.phase_reset().next(*phase, 1.);
        true
    }

    /// A restarted period of n waits for n+1 design samples.
    pub fn ticks_per_second(&self) -> f64 {
        let ticks = self.step * 44100.;
        if self.mode == Sampling::Continuous {
            ticks
        } else {
            ticks / (1. + self.step)
        }
    }

    fn reduction(control: f32, room: bool, curve: impl FnOnce(f64) -> f64) -> Self {
        let mut step = f64::from(control) * 2.0;
        let stepped = step <= 1.0;
        if !stepped {
            step = 1.0 - (step - 1.0);
        }
        step = curve(step).clamp(0.0005, 1.0);
        let trim = if stepped {
            let fraction = (1.0 / step).floor();
            step = 1.0 / fraction;
            1.0 - step * (fraction / (fraction + 1.0))
        } else {
            if room {
                step *= 0.5;
            }
            1.0 - (step * 0.5).powf(1.0 / (step * 0.5))
        };
        Self {
            step,
            trim,
            mode: if stepped {
                Sampling::Stepped
            } else {
                Sampling::Continuous
            },
        }
    }
}

/// The stepped clock includes a complete extra sample in its average.
/// A mode switch can otherwise halve the gain in one capture. Blend
/// complete histories at a division boundary. The continuous half
/// remains one moving clock, including during the outgoing fade.
#[derive(Debug)]
pub struct CaptureFade<T> {
    states: [T; 2],
    motion: Clock,
    fade: crate::ramp::Crossfade<Option<Clock>>,
}

impl<T: Default> Default for CaptureFade<T> {
    fn default() -> Self {
        Self {
            states: Default::default(),
            motion: Clock::legacy(1.),
            fade: Default::default(),
        }
    }
}

impl<T: Clone> CaptureFade<T> {
    pub fn render(
        &mut self,
        clock: Clock,
        rate: f64,
        mut process: impl FnMut(&mut T, &Clock) -> [f64; 2],
    ) -> [f64; 2] {
        let division = if clock.mode == Sampling::Continuous {
            self.motion = clock;
            None
        } else {
            Some(clock)
        };
        self.fade
            .render_with(division, rate, &mut self.states, |fixed, state| {
                process(state, fixed.as_ref().unwrap_or(&self.motion))
            })
    }
}

/// Stereo input accumulation and quadratic Bézier interpolation. The two
/// clocks use independent histories, one for the room and one for its filter.
#[derive(Debug, Clone)]
pub struct Resampler {
    phase: f64,
    previous_input: [f64; 2],
    sum: [f64; 2],
    previous_sum: [f64; 2],
    points: [[f64; 2]; 3],
    previous_output: [f64; 2],
}

impl Default for Resampler {
    fn default() -> Self {
        Self {
            phase: 1.0,
            previous_input: [0.0; 2],
            sum: [0.0; 2],
            previous_sum: [0.0; 2],
            points: [[0.0; 2]; 3],
            previous_output: [0.0; 2],
        }
    }
}

impl Resampler {
    pub fn accumulate(&mut self, input: [f64; 2], clock: &Clock) -> Option<[f64; 2]> {
        self.phase += clock.step;
        for (channel, sample) in input.iter().enumerate() {
            self.sum[channel] += (sample + self.previous_input[channel]) * clock.step;
        }
        self.previous_input = input;
        if self.phase <= 1.0 {
            return None;
        }
        self.phase = clock.phase_reset().next(self.phase, 1.0);
        if clock.mode == Sampling::Legacy {
            return Some(std::mem::take(&mut self.sum));
        }
        let averaged = array::from_fn(|ch| (self.sum[ch] + self.previous_sum[ch]) * 0.5);
        self.previous_sum = std::mem::take(&mut self.sum);
        Some(averaged)
    }

    pub fn push(&mut self, value: [f64; 2]) {
        self.points = [value, self.points[0], self.points[1]];
    }

    pub fn interpolate(&mut self, clock: &Clock, gain: f64) -> [f64; 2] {
        let x = self.phase * clock.trim;
        let [a, b, c] = self.points;
        array::from_fn(|ch| {
            let cb = c[ch] * (1.0 - x) + b[ch] * x;
            let ba = b[ch] * (1.0 - x) + a[ch] * x;
            let current = (b[ch] + cb * (1.0 - x) + ba * x) * gain;
            if clock.mode == Sampling::Legacy {
                return current;
            }
            let output = current + self.previous_output[ch];
            self.previous_output[ch] = current;
            output
        })
    }
}

/// The filter and listener position defaults are part of the room's tuning.
pub const fn positioned(filter: f32, position: f32) -> [crate::Parameter; 6] {
    use crate::Parameter;
    [
        Parameter::percent("Feedback", 0.5),
        Parameter::percent("Rate Reduction", 0.5),
        Parameter::percent("Filter", filter),
        Parameter::percent("Early Reflections", 0.5).short("Early Ref"),
        Parameter::percent("Position", position),
        Parameter::percent("Dry/Wet", 0.5),
    ]
}

pub trait Room: Send {
    const LENGTHS: [[usize; 6]; 6];
    const REGEN_EXPONENT: f64 = 3.0;
    const FILTER_EARLY: bool = false;
}

#[derive(Debug)]
pub struct Reverb<R> {
    early: PositionedEarly,
    tail: Tail,
    room: Resampler,
    filter: CaptureFade<Resampler>,
    noise: crate::noise::Stereo,
    tuning: std::marker::PhantomData<R>,
}

impl<R: Room> Default for Reverb<R> {
    fn default() -> Self {
        Self {
            early: PositionedEarly::new(R::LENGTHS),
            tail: Tail::new(R::LENGTHS),
            room: Resampler::default(),
            filter: Default::default(),
            noise: crate::noise::Stereo::default(),
            tuning: std::marker::PhantomData,
        }
    }
}

impl<R: Room> Reverb<R> {
    fn reflections(
        &mut self,
        input: [f64; 2],
        clock: Clock,
        rate: f64,
        regen: f64,
        early_gain: f64,
    ) -> [f64; 2] {
        let reflections = self.early.process(input);
        let filtered = self.filter.render(clock, rate, |filter, clock| {
            if let Some(frame) = filter.accumulate(reflections, clock) {
                filter.push(frame);
            }
            filter.interpolate(clock, 0.0625)
        });
        let tail = self
            .tail
            .process(filtered, regen, 0.001953125, FirstTap::Rectified);
        let early = if R::FILTER_EARLY {
            filtered
        } else {
            reflections
        };
        array::from_fn(|ch| tail[ch] + early[ch] * early_gain)
    }
}

impl<R: Room> crate::Kernel<6> for Reverb<R> {
    fn reset(&mut self) {
        self.early.reset();
        self.tail.reset();
        self.room = Resampler::default();
        self.filter = Default::default();
        self.noise = crate::noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        _rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[regen, rate, filter, early, position, _] = params;
        let feedback = (0.0009765625 + 0.0009765625 + 0.001953125) * 0.3333333;
        let regen = (1.0 - (1.0 - f64::from(regen)).powf(R::REGEN_EXPONENT)) * feedback;
        let room_clock = Clock::room(rate);
        let filter_clock = Clock::filter(filter);
        let early_gain = f64::from(early);
        self.early.set_position(position);
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.noise.high_gain_input(*l, *r);
            if let Some(input) = self.room.accumulate(frame, &room_clock) {
                let output = self.reflections(
                    input,
                    filter_clock,
                    room_clock.ticks_per_second(),
                    regen,
                    early_gain,
                );
                self.room.push(output);
            }
            let output = self.room.interpolate(&room_clock, -0.0625);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_send_keeps_headroom_before_softening_overloads() {
        for x in [0., 0.1, 1., 4., 8.] {
            assert_eq!(room_send([x, -x]), [x, -x]);
        }
        assert_eq!(room_send([16., -16.]), [12., -12.]);
        assert_eq!(room_send([f64::MAX, -f64::MAX]), [16., -16.]);
    }

    #[test]
    fn fixed_clock_treats_both_signs_of_zero_as_the_slowest_subdivision() {
        let slow = Clock::legacy(1. / 2000.);
        for control in [
            -0.,
            0.,
            f32::from_bits(1),
            f32::MIN_POSITIVE,
            0.0005_f32.next_down(),
        ] {
            assert_eq!(Clock::fixed(control), slow);
        }
        // 0.0005 rounds upward in f32. Keep the original division and
        // truncation for positive values around each period boundary.
        for n in 1..=2000 {
            let boundary = 1. / n as f32;
            for control in [boundary.next_down(), boundary, boundary.next_up()] {
                let period = (1. / f64::from(control)).floor().clamp(1., 2000.);
                assert_eq!(Clock::fixed(control), Clock::legacy(1. / period));
            }
        }
    }

    #[test]
    fn shortening_a_delay_preserves_the_previous_write_position() {
        let mut line = Delay::new(4);
        let storage = line.samples.as_ptr();
        assert_eq!(line.process(1.0), 0.0);
        assert_eq!(line.process(2.0), 0.0);
        // The new ring ends at slot 1. The old cursor still writes slot 3.
        assert_eq!(line.push(3.0, 1), 0.0);
        assert_eq!(line.push(4.0, 1), 1.0);
        assert_eq!(line.process(5.0), 2.0);
        assert_eq!(line.process(6.0), 3.0);
        line.reset();
        assert_eq!(line.samples.as_ptr(), storage);
        assert_eq!(line.current(), 0.0);
        assert_eq!(line.write, 1);
    }

    #[test]
    fn early_tap_selection_is_bounded_at_both_ends() {
        let positions =
            RoomPositions::new(array::from_fn(|i| array::from_fn(|j| 35 - (6 * i + j))));
        let select = |position| positions.at(RoomPositions::index(position));
        let first = select(0.);
        let last = select(1.);
        assert_eq!(first, [[3, 7, 8], [2, 4, 6], [0, 1, 5]]);
        assert_eq!(last, first.map(|row| row.map(|n| n + 27)));
        assert_eq!(select(-0.5), first);
        assert_eq!(select(f32::NAN), first);
        assert_eq!(select(1.5), last);
    }

    #[test]
    fn shared_early_inputs_match_separate_lines_at_wrap_and_after_reset() {
        let lengths = [[0, 11, 3], [7, 1, 5], [23, 6, 8]];
        let mut compact = EarlyLines::<3, 2>::new(lengths);
        let mut separate = delay_banks(lengths);
        for lap in 0..2 {
            compact.reset();
            reset_banks(&mut separate);
            for i in 0..240 {
                let input = [f64::from(i + lap), -f64::from(2 * i + 1)];
                let mut reference = input.map(|sample| [sample; 3]);
                for (taps, rows) in reference.iter_mut().zip(&mut separate) {
                    for (n, row) in rows.iter_mut().enumerate() {
                        if n > 0 {
                            *taps = diffuse_three(*taps);
                        }
                        for (tap, line) in taps.iter_mut().zip(row) {
                            *tap = line.process(*tap);
                        }
                    }
                }
                assert_eq!(compact.process(input, diffuse_three), reference);
            }
        }
    }

    #[test]
    fn transposed_early_heads_match_independent_transitions() {
        // Duplicates can leave one pair of heads still while its neighbors move.
        let late = array::from_fn(|r| array::from_fn(|i| (r * 6 + i) * 3 / 4));
        let positions = RoomPositions::new(late);
        let mut reference = delay_banks(positions.at(RoomPositions::index(1.)));
        let mut shared = PositionedEarly::new(late);
        for pass in 0..2 {
            reset_banks(&mut reference);
            shared.reset();
            let mut heads: [[[crate::ramp::Crossfade<usize>; 3]; 3]; 2] = Default::default();
            for tick in 0_i32..1024 {
                let position = match tick % 211 {
                    0..=50 | 74..=84 => 0.,
                    85..=103 => (tick % 17) as f32 / 16.,
                    _ => 1.,
                };
                let rate = [22_050., 17_302., 441., 11_025.][(tick as usize / 87) % 4];
                let input = [f64::from(pass + tick), f64::from(-tick - 1) * 0.75];
                shared.set_position(position);
                let lengths = stereo_layout(positions.at(RoomPositions::index(position)));
                let mut want = input.map(|x| [x; 3]);
                for (ch, bank) in reference.iter_mut().enumerate() {
                    for (row, stage) in bank.iter_mut().enumerate() {
                        if row > 0 {
                            want[ch] = diffuse_three(want[ch]);
                        }
                        for (i, tap) in stage.iter_mut().enumerate() {
                            tap.record(want[ch][i]);
                            let (a, b, x) = heads[ch][row][i].advance(lengths[ch][row][i], rate);
                            let first = tap.at_age(a + 1);
                            want[ch][i] = if a == b {
                                first
                            } else {
                                first * (1. - x) + tap.at_age(b + 1) * x
                            };
                        }
                    }
                }
                assert_eq!(shared.taps(input, rate), want);
            }
        }
    }

    #[test]
    fn moving_early_taps_only_read_the_current_recording() {
        for length in [0, 1, 7, 18, 175] {
            let mut line = Delay::new(length);
            for lap in 0..2 {
                line.reset();
                let mut head = Default::default();
                for tick in 0..512 {
                    // Below 500 Hz a complete fade takes one tick.
                    let delay = (tick * 31) % (length + 1);
                    let sample = |i: usize| (lap * 512 + i + 1) as f64;
                    let want = if delay > tick {
                        0.
                    } else {
                        sample(tick - delay)
                    };
                    line.record(sample(tick));
                    assert_eq!(
                        EarlyTap::advance(&mut head, delay, 441.).read(&mut line),
                        want
                    );
                }
            }
        }
    }

    #[test]
    fn early_reflections_blend_in_network_time() {
        let mut line = Delay::new(200);
        let mut head = Default::default();
        let mut push = |sample, delay| {
            line.record(sample);
            EarlyTap::advance(&mut head, delay, 22_050.).read(&mut line)
        };
        for _ in 0..200 {
            push(1., 0);
        }
        for tick in 1..=45 {
            let got = push(0., 200);
            let expected = (f64::from(tick) / 44.1).min(1.);
            assert!((expected - got).abs() < 1e-14);
        }
    }

    #[test]
    fn every_stereo_tap_advances_once_per_tick() {
        let lengths = array::from_fn(|r| array::from_fn(|c| 1 + r * 6 + c));
        let mut tail = Tail::new(lengths);
        for _ in 0..43 {
            tail.process([0.25, -0.5], 0.001, 1.0, FirstTap::Rectified);
        }
        // ZA and ZB on the right are consecutive stages of the same lane.
        assert_eq!(tail.delays[1][4][4].samples.len(), lengths[4][1] + 1);
        assert_eq!(tail.delays[1][3][4].samples.len(), lengths[4][2] + 1);
        for tap in tail.delays.iter().flatten().flatten() {
            assert_eq!(tap.write, 44 % tap.samples.len());
        }
        tail.reset();
        assert_eq!(
            tail.process([0.0; 2], 0.001, 1.0, FirstTap::Rectified),
            [0.0; 2]
        );
    }

    #[test]
    fn filter_accumulates_the_right_input_independently() {
        let clock = Clock::filter(0.5);
        let mut filter = Resampler::default();
        assert_eq!(filter.accumulate([1.0, -0.5], &clock), Some([0.5, -0.25]));
        assert_eq!(filter.accumulate([0.0, 0.0], &clock), None);
        assert_eq!(filter.accumulate([0.0, 1.0], &clock), Some([1.0, 0.0]));
    }
}
