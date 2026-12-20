//! The six kPlate models share five stages of diffusion. The lettered plates
//! feed that network from early reflections. The 140 and 240 feed it through
//! a bass delay and modulate the final stage.

use crate::{
    Kernel, Precision, biquad,
    linked::curve::Follower,
    noise,
    ramp::Controls,
    resample::WetClock,
    reverb::{self, Clock, CompensatedDelay, Resampler, RoomTap, diffuse_five},
};
use std::{array, marker::PhantomData};

type Frame = [f64; 2];
type Taps = [[f64; 5]; 2];

/// A fixed-length tap reads the oldest sample immediately before replacing it.
/// This also supplies the input to an all-pass section without an extra read.
#[derive(Debug)]
struct Tap {
    start: usize,
    end: usize,
    index: usize,
}

impl Tap {
    #[inline]
    fn tick(&mut self, storage: &mut [f64], input: f64, allpass: f64) -> f64 {
        let slot = &mut storage[self.index];
        self.index += 1;
        if self.index == self.end {
            self.index = self.start;
        }
        if allpass == 0.0 {
            return std::mem::replace(slot, input);
        }
        let delayed = *slot;
        *slot = input - delayed * allpass;
        *slot * allpass + delayed
    }
}

/// One allocation for the whole stereo matrix. As in the other Airwindows
/// reverbs, the right channel traverses columns from right to left.
#[derive(Debug)]
struct Matrix<const N: usize> {
    storage: Box<[f64]>,
    taps: [[[Tap; N]; N]; 2],
}

impl<const N: usize> Matrix<N> {
    fn new(lengths: [[usize; N]; N]) -> Self {
        let mut end = 0;
        let taps = reverb::stereo_layout(lengths).map(|channel| {
            channel.map(|row| {
                row.map(|length| {
                    let start = end;
                    end += length;
                    Tap {
                        start,
                        end,
                        index: start,
                    }
                })
            })
        });
        Self {
            storage: vec![0.0; end].into_boxed_slice(),
            taps,
        }
    }

    fn reset(&mut self) {
        self.storage.fill(0.0);
        for tap in self.taps.iter_mut().flatten().flatten() {
            tap.index = tap.start;
        }
    }

    #[inline]
    fn stage(&mut self, stage: usize, values: &mut [[f64; N]; 2], allpass: [[f64; N]; 2]) {
        for (ch, lanes) in values.iter_mut().enumerate() {
            for (i, value) in lanes.iter_mut().enumerate() {
                *value = self.taps[ch][stage][i].tick(&mut self.storage, *value, allpass[ch][i]);
            }
        }
    }
}

impl Matrix<3> {
    fn reflections(&mut self, input: Frame) -> Frame {
        let mut taps = input.map(|x| [x; 3]);
        self.stage(0, &mut taps, [[0.5; 3]; 2]);
        for stage in 1..3 {
            taps = taps.map(|[a, b, c]| [(b + c) - a, (a + c) - b, (a + b) - c]);
            self.stage(stage, &mut taps, [[0.5; 3]; 2]);
        }
        taps.map(|[a, b, c]| (a + b + c) * 0.25)
    }
}

#[derive(Debug)]
struct Tank {
    delays: Matrix<5>,
    feedback: Taps,
}

impl Tank {
    fn new(lengths: [[usize; 5]; 5]) -> Self {
        Self {
            delays: Matrix::new(lengths),
            feedback: [[0.0; 5]; 2],
        }
    }

    fn reset(&mut self) {
        self.delays.reset();
        self.feedback = [[0.0; 5]; 2];
    }

    fn excite(&self, frame: Frame, regen: f64) -> Taps {
        array::from_fn(|ch| self.feedback[ch].map(|value| frame[ch] + value * regen))
    }

    /// kPlateA–C cross only a prefix of the feedback lanes. The other
    /// plates exchange all five.
    fn return_signal(&mut self, taps: Taps, crossed: usize) -> Frame {
        self.feedback = taps.map(diffuse_five);
        let [left, right] = &mut self.feedback;
        left[..crossed].swap_with_slice(&mut right[..crossed]);
        taps.map(|[a, b, c, d, e]| (a + b + c + d + e) * 0.0016)
    }
}

fn average(current: f64, previous: &mut f64) -> f64 {
    (current + std::mem::replace(previous, current)) * 0.5
}

#[derive(Debug)]
struct Mix {
    wet: f64,
    dry: f64,
}

impl Mix {
    fn new(control: f32) -> Self {
        // The middle of the control is unity on both paths.
        let wet = f64::from(control) * 2.0;
        Self {
            wet: wet.clamp(0.0, 1.0),
            dry: (2.0 - wet).clamp(0.0, 1.0),
        }
    }

    fn ramped(&self, controls: &mut Controls<2>, rate: f64) -> Self {
        let [wet, dry] = controls.follow([self.wet, self.dry], rate);
        Self { wet, dry }
    }

    fn blend(&self, wet: Frame, dry: Frame) -> Frame {
        array::from_fn(|ch| wet[ch] * self.wet + dry[ch] * self.dry)
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Drive {
    Parabolic,
    HalfLevel,
    Sine,
}

pub trait ClassicTuning: Send {
    const EARLY: [[usize; 3]; 3];
    const TAIL: [[usize; 5]; 5];
    const DAMPING_SCALE: f64;
    const DAMPING_OFFSET: f64;
    const BAND_EDGES: [f64; 2];
    const RESONANCE: [f64; 4];
    const DRIVE: Drive;
    const INPUT_SMOOTHING: usize;
    const OUTPUT_SMOOTHING: usize;
    const FIRST_DAMPED_STAGE: usize;
    const CROSSED_LANES: usize;
}

fn high_pass(x: f64, history: &mut f64, amount: f64) -> f64 {
    *history = *history * (1.0 - amount) + x * amount;
    x - *history
}

impl Drive {
    fn shape_input(&self, sample: f64) -> f64 {
        let x = match self {
            Self::Sine => return sample,
            Self::HalfLevel => sample * 2.0,
            Self::Parabolic => sample,
        };
        let x = x.clamp(-1.4137166941154, 1.4137166941154);
        if x > 0.0 {
            x / 2.0 * (2.8274333882308 - x)
        } else {
            -(x / -2.0) * (2.8274333882308 + x)
        }
    }

    fn decode(&self, sample: f64) -> f64 {
        if matches!(self, Self::Sine) {
            return sample.clamp(-1.0, 1.0).asin();
        }
        let x = sample.clamp(-2.8, 2.8);
        if x > 0.0 {
            x * 2.0 / (2.8274333882308 - x)
        } else {
            -(x * -2.0) / (2.8274333882308 + x)
        }
    }
}

#[derive(Debug)]
struct Input {
    smoothing: [Frame; 2],
    low_cut: [Frame; 2],
    gain: Follower<1>,
    previous: Frame,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            smoothing: [[0.0; 2]; 2],
            low_cut: [[0.0; 2]; 2],
            gain: Follower::default(),
            previous: [0.0; 2],
        }
    }
}

impl Input {
    fn process<T: ClassicTuning>(&mut self, mut frame: Frame, pad: f64, cut: f64) -> Frame {
        for (ch, sample) in frame.iter_mut().enumerate() {
            let mut x = *sample * pad;
            for history in &mut self.smoothing[..T::INPUT_SMOOTHING] {
                x = average(x, &mut history[ch]);
            }
            if matches!(T::DRIVE, Drive::Sine) {
                x = crate::clip::sine(x);
            }
            x = high_pass(x, &mut self.low_cut[0][ch], cut);
            x *= if matches!(T::DRIVE, Drive::HalfLevel) {
                0.25
            } else {
                0.5
            };
            *sample = x;
        }
        let driven = self.gain.process(frame);
        array::from_fn(|ch| {
            let x = high_pass(
                T::DRIVE.shape_input(driven[ch]),
                &mut self.low_cut[1][ch],
                cut,
            );
            average(x, &mut self.previous[ch])
        })
    }
}

#[derive(Debug, Default)]
struct Output {
    gain: [Follower<1>; 2],
    smoothing: [Frame; 3],
}

impl Output {
    fn process(&mut self, mut frame: Frame, smoothing: usize, dry: Frame) -> Frame {
        for (ch, sample) in frame.iter_mut().enumerate() {
            *sample = self.gain[ch].room_return(*sample, 0.5, dry);
            for history in &mut self.smoothing[..smoothing] {
                *sample = average(*sample, &mut history[ch]);
            }
        }
        frame
    }
}

#[derive(Debug, Default)]
struct Damping {
    filters: [biquad::Stereo; 4],
    smoothing: [Frame; 5],
}

impl Damping {
    fn tune<T: ClassicTuning>(&mut self, rate: f64) {
        let [a, d] = T::BAND_EDGES.map(|hz| hz / rate);
        let frequencies = [a, (a + a + d) / 3.0, (a + d + d) / 3.0, d];
        for (i, filter) in self.filters.iter_mut().enumerate() {
            filter.tune_bandpass(frequencies[i], T::RESONANCE[i]);
        }
    }

    // The first lane has a bandpass on the first four stages. A separate
    // two-sample average on the second lane enters at a model-specific stage.
    fn apply<T: ClassicTuning>(&mut self, stage: usize, taps: &mut Taps) {
        if let Some(filter) = self.filters.get_mut(stage) {
            taps[0][0] = filter.left(taps[0][0]);
            taps[1][0] = filter.right(taps[1][0]);
        }
        if stage >= T::FIRST_DAMPED_STAGE {
            for (lanes, history) in taps.iter_mut().zip(&mut self.smoothing[stage]) {
                lanes[1] = average(lanes[1], history);
            }
        }
    }
}

// Half a second of history on the room clock, plus the wrap slot
// owned by RoomTap.
const MAX_PREDELAY: usize = WetClock::BASE as usize / 2;

#[derive(Debug)]
pub struct Classic<T> {
    input: Input,
    early: Matrix<3>,
    predelay: RoomTap,
    tank: Tank,
    damping: Damping,
    output: Output,
    monitor: WetClock,
    mix: Controls<2>,
    noise: noise::Stereo,
    tuning: PhantomData<T>,
}

impl<T: ClassicTuning> Default for Classic<T> {
    fn default() -> Self {
        Self {
            input: Input::default(),
            early: Matrix::new(T::EARLY),
            predelay: RoomTap::new(MAX_PREDELAY),
            tank: Tank::new(T::TAIL),
            damping: Damping::default(),
            output: Output::default(),
            monitor: WetClock::default(),
            mix: Controls::default(),
            noise: noise::Stereo::default(),
            tuning: PhantomData,
        }
    }
}

impl<T: ClassicTuning> Classic<T> {
    fn process_tank(&mut self, input: Frame, regen: f64) -> Frame {
        let mut taps = self.tank.excite(input, regen);
        for stage in 0..5 {
            if stage != 0 {
                taps = taps.map(diffuse_five);
            }
            self.tank.delays.stage(stage, &mut taps, [[0.0; 5]; 2]);
            self.damping.apply::<T>(stage, &mut taps);
        }
        self.tank.return_signal(taps, T::CROSSED_LANES)
    }
}

impl<T: ClassicTuning> Kernel<5> for Classic<T> {
    fn reset(&mut self) {
        self.input = Input::default();
        self.early.reset();
        self.predelay.reset();
        self.tank.reset();
        self.damping = Damping::default();
        self.output = Output::default();
        self.monitor = WetClock::default();
        self.mix = Controls::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [pad, damping, cut, predelay, wet] = *params;
        let rate = WetClock::BASE;
        let regen = (f64::from(damping) * T::DAMPING_SCALE + T::DAMPING_OFFSET) * 0.0001 + 0.00024;
        let cut = (f64::from(cut) * 0.3 + 0.04) * 1000.0 / rate;
        let length = (rate * (f64::from(predelay).powf(2.0) * 0.5)) as usize;
        let mix = Mix::new(wet);
        self.damping.tune::<T>(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(sample) = self.monitor.input(dry, sample_rate) {
                let source = self.input.process::<T>(sample, f64::from(pad), cut);
                let early = self.early.reflections(source);
                let delayed = self.predelay.push(early, length);
                let tail = self.process_tank(delayed, regen);
                let output = self.output.process(tail, T::OUTPUT_SMOOTHING, sample);
                self.monitor.push(output.map(|x| T::DRIVE.decode(x)));
            }
            let wet = self.monitor.smooth();
            let mix = mix.ramped(&mut self.mix, sample_rate);
            [*l, *r] = self.noise.output(mix.blend(wet, dry), precision);
        }
    }
}

pub trait ModulatedTuning: Send {
    const TAIL: [[usize; 5]; 5];
    const BASS_DELAY: usize;
    fn regen(curve: f64) -> f64;
    fn blur(regen: f64) -> f64;
}

const MODULATED_PREDELAY: usize = 16000;

#[derive(Debug)]
struct BassDelay {
    predelay: CompensatedDelay<Frame>,
    previous: Frame,
    sub: [[f64; 3]; 2],
    delay: CompensatedDelay<Frame>,
}

impl BassDelay {
    fn new(length: usize) -> Self {
        Self {
            predelay: CompensatedDelay::new(MODULATED_PREDELAY),
            previous: [0.0; 2],
            sub: [[0.0; 3]; 2],
            delay: CompensatedDelay::new(length),
        }
    }

    fn reset(&mut self) {
        self.predelay.reset();
        self.previous = [0.0; 2];
        self.sub = [[0.0; 3]; 2];
        self.delay.reset();
    }

    /// Remove the bass from the full-range signal and add it back later at
    /// double level. Limit the filter gain so an overload cannot leave the
    /// bass history growing even after the input goes silent.
    fn process(&mut self, input: Frame, predelay: usize, bass_delay: usize, frame: usize) -> Frame {
        let delayed = self.predelay.push(input, predelay, frame);
        let previous = std::mem::replace(&mut self.previous, delayed);
        let average: Frame = array::from_fn(|ch| (delayed[ch] + previous[ch]) * 0.125);
        let bass = array::from_fn(|ch| {
            -crate::bass::extract(average[ch] * 0.00187, &mut self.sub[ch]) * 16.0
        });
        let late = self.delay.push(bass, bass_delay, frame);
        array::from_fn(|ch| average[ch] - bass[ch] + late[ch] * 2.0)
    }
}

#[derive(Debug)]
struct Vibrato {
    phase: Frame,
    previous: Frame,
}

impl Default for Vibrato {
    fn default() -> Self {
        Self {
            phase: [0.0, std::f64::consts::FRAC_PI_4],
            previous: [0.0; 2],
        }
    }
}

impl Vibrato {
    fn process(&mut self, ch: usize, sample: f64, seed: u32) -> f64 {
        let previous = std::mem::replace(&mut self.previous[ch], sample);
        let phase = &mut self.phase[ch];
        *phase += f64::from(seed) * 5e-14;
        if *phase > std::f64::consts::TAU {
            *phase -= std::f64::consts::TAU;
        }
        let position = phase.sin() + 1.0;
        if position < 1.0 {
            // Both weights use the current sample in this half-cycle. Keep
            // the two products to preserve the feedback's rounding.
            sample * (1.0 - position) + sample * position
        } else {
            sample * (1.0 - (position - 1.0)) + previous * (position - 1.0)
        }
    }
}

#[derive(Debug)]
struct Decay {
    regen: f64,
    blur: f64,
    scale: f64,
    rebound: f64,
}

impl Decay {
    fn new<T: ModulatedTuning>(control: f64) -> Self {
        Self {
            regen: T::regen(1.0 - (1.0 - control).powf(2.0)),
            blur: T::blur(control),
            scale: (1.0 - control).powf(3.0) * -1e-7,
            // At maximum Regen the bias stops learning. Let it forget
            // at least 1/2048 per tank tick so an earlier DC offset
            // cannot keep driving the quadratic feedback indefinitely.
            rebound: (control.powf(2.0) * 24.448 + 39.552).min(63.96875),
        }
    }
}

#[derive(Debug, Default)]
struct Feedback {
    bias: f64,
    previous: f64,
}

impl Feedback {
    fn shape(&mut self, mut value: f64, decay: &Decay) -> f64 {
        if value.abs() < 2000.0 {
            value += 2.0 * value * value * self.bias;
            self.bias += (value - value.sin()) * decay.scale;
        }
        self.bias = noise::flush_tiny((self.bias * 0.015625).sin() * decay.rebound);
        value * (1.0 - decay.blur) + std::mem::replace(&mut self.previous, value) * decay.blur
    }
}

#[derive(Debug)]
pub struct Modulated<T> {
    sampler: Resampler,
    monitor: WetClock,
    random: noise::Stereo,
    mix: Controls<2>,
    frames: usize,
    input: BassDelay,
    tank: Tank,
    vibrato: Vibrato,
    feedback: [[Feedback; 5]; 2],
    noise: noise::Stereo,
    tuning: PhantomData<T>,
}

impl<T: ModulatedTuning> Default for Modulated<T> {
    fn default() -> Self {
        Self {
            sampler: Resampler::default(),
            random: Default::default(),
            monitor: Default::default(),
            mix: Default::default(),
            frames: 0,
            input: BassDelay::new(T::BASS_DELAY),
            tank: Tank::new(T::TAIL),
            vibrato: Vibrato::default(),
            feedback: Default::default(),
            noise: noise::Stereo::default(),
            tuning: PhantomData,
        }
    }
}

impl<T: ModulatedTuning> Modulated<T> {
    fn process_tank(&mut self, input: Frame, decay: &Decay) -> Frame {
        let mut taps = self.tank.excite(input, decay.regen);
        for stage in 0..4 {
            self.tank.delays.stage(stage, &mut taps, [[0.0; 5]; 2]);
            taps = taps.map(diffuse_five);
        }

        // Delay U is an all-pass followed by vibrato. The transposed right
        // matrix puts that delay on the last lane instead of the first.
        let mut allpass = [[0.0; 5]; 2];
        allpass[0][0] = 0.6180339887498949;
        allpass[1][4] = 0.6180339887498949;
        self.tank.delays.stage(4, &mut taps, allpass);
        taps[0][0] = self.vibrato.process(0, taps[0][0], self.random.left);
        taps[1][4] = self.vibrato.process(1, taps[1][4], self.random.right);
        let tail = self.tank.return_signal(taps, 5);
        for (state, value) in self
            .feedback
            .iter_mut()
            .flatten()
            .zip(self.tank.feedback.iter_mut().flatten())
        {
            *value = state.shape(*value, decay);
        }
        tail
    }
}

impl<T: ModulatedTuning> Kernel<5> for Modulated<T> {
    fn reset(&mut self) {
        self.sampler = Resampler::default();
        self.random = Default::default();
        self.monitor = Default::default();
        self.mix = Default::default();
        self.frames = 0;
        self.input.reset();
        self.tank.reset();
        self.vibrato = Vibrato::default();
        self.feedback = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [pad, regen, resolution, predelay, wet] = *params;
        let decay = Decay::new::<T>(f64::from(regen));
        let clock = Clock::fixed(resolution, sample_rate);
        let predelay = (f64::from(MODULATED_PREDELAY as f32 * predelay) * clock.step) as usize;
        let bass_delay = (T::BASS_DELAY as f64 * clock.step) as usize;
        let mut mix = Mix::new(wet);
        mix.wet *= mix.wet;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(frame) = self.monitor.input(dry, sample_rate) {
                self.frames = self.frames.wrapping_add(1);
                let padded = frame.map(|x| x * f64::from(pad));
                if let Some(input) = self.sampler.accumulate(padded, &clock) {
                    let delayed = self.input.process(input, predelay, bass_delay, self.frames);
                    let output = self.process_tank(delayed, &decay);
                    self.sampler.push(output);
                }
                self.random.advance();
                self.monitor.push(self.sampler.interpolate(&clock, 0.125));
            }
            let mix = mix.ramped(&mut self.mix, sample_rate);
            let wet = self.monitor.smooth().map(|x| x.clamp(-1., 1.));
            [*l, *r] = self.noise.output(mix.blend(wet, dry), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_bias_falls_to_zero_even_at_maximum_rebound() {
        let mut memory = Feedback {
            bias: 0.5,
            previous: 0.,
        };
        let decay = Decay {
            scale: 0.,
            regen: 1.,
            blur: 0.,
            rebound: 63.96875,
        };
        for _ in 0..131_072 {
            memory.shape(0., &decay);
        }
        assert_eq!(memory.bias, 0.);
    }

    #[test]
    fn lengthening_the_bass_delay_does_not_replay_an_expired_impulse() {
        let mut bass = BassDelay::new(16);
        for i in 0..16 {
            let input = if i == 10 { 0.125 } else { 0.0 };
            bass.process([input, -input], 1, 16, i + 1);
        }
        for i in 0..512 {
            bass.process([0.0; 2], 1, 8, 17 + i);
        }
        for i in 0..32 {
            let output = bass.process([0.0; 2], 1, 16, 529 + i);
            assert!(
                output.into_iter().all(|sample| sample.abs() < 1e-8),
                "{output:?}"
            );
        }
    }

    #[test]
    fn recency_of_the_bass_tap_depends_on_host_time() {
        let peak = |spacing| {
            let mut line = BassDelay::new(16_000);
            let mut frame = 0;
            let mut tick = |delta, length, input| {
                frame += delta;
                line.process([input, -input], 0, length, frame)[0].abs()
            };
            for i in 0..200 {
                tick(2, 16_000, if i == 99 { 0.125 } else { 0. });
            }
            for _ in 0..65 {
                tick(spacing, 8, 0.);
            }
            (0..256).map(|_| tick(2, 16_000, 0.)).fold(0., f64::max)
        };
        assert!(peak(2) > 0.001);
        assert!(peak(2_001) < 1e-8);
    }

    #[test]
    fn bass_history_remains_finite_after_overload() {
        let mut bass = BassDelay::new(8);
        // At full resolution the accumulator delivers four times a steady
        // input, which made the old filter diverge within a few dozen ticks.
        for i in 0..1024 {
            let input = if i < 512 { 4.0 * 2048.0 } else { 0.0 };
            let output = bass.process([input, -input], 0, 8, i + 1);
            assert!(output.into_iter().all(f64::is_finite));
            assert!(bass.sub.iter().flatten().all(|x| x.is_finite()));
        }
    }

    #[test]
    fn allpass_taps_read_before_replacing_and_reset_in_place() {
        let mut matrix = Matrix::new([[2, 3], [1, 4]]);
        let storage = matrix.storage.as_ptr();
        let mut frame = [[1.0; 2]; 2];
        matrix.stage(0, &mut frame, [[0.5; 2]; 2]);
        assert_eq!(frame, [[0.5; 2]; 2]);
        // Delays in this stage are [2,3] on the left and [3,4] on the right.
        for expected in [
            [[0.0, 0.0], [0.0, 0.0]],
            [[0.75, 0.0], [0.0, 0.0]],
            [[0.0, 0.75], [0.75, 0.0]],
            [[-0.375, 0.0], [0.0, 0.75]],
        ] {
            frame = [[0.0; 2]; 2];
            matrix.stage(0, &mut frame, [[0.5; 2]; 2]);
            assert_eq!(frame, expected);
        }
        matrix.reset();
        assert_eq!(matrix.storage.as_ptr(), storage);
        assert!(matrix.storage.iter().all(|&x| x == 0.0));
        assert!(
            matrix
                .taps
                .iter()
                .flatten()
                .flatten()
                .all(|tap| tap.index == tap.start)
        );
    }
}
