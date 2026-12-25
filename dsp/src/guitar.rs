//! The guitar models split each stage into successive residual bands.
use crate::{
    filters::angle::{Bank, Pole},
    stages::{Depth, SilentFrames, release_gain},
};

pub mod amp;

/// Each partial sum feeds the next nonlinear stage. Replacing just the
/// residual poles changes the result again at every stage. The detector,
/// speaker and clip histories all use the same 44.1 kHz design interval.
pub type Voiced<T> = crate::resample::Serial<T, 10, 44100>;

/// The gate listens to the original input. The loudspeaker and
/// distortion stages receive the band-limited signal at the same time.
/// Otherwise the leading edge of an above-threshold attack can fall
/// below the threshold, changing the hold for the entire first cycle.
#[derive(Debug, Default)]
pub struct Gated<T, const DECORRELATED: bool> {
    voice: Voice<T>,
    clock: crate::resample::Parallel<([f32; 10], [f64; 2])>,
}

/// Only the stage nonlinearity and its optional memory differ
/// between the two gated guitar models.
pub trait GatedShaper: Default + Send {
    fn retire(&mut self, _stage: usize) {}
    fn process(&mut self, stage: usize, drive: f64, frame: [f64; 2]) -> [f64; 2];
}

#[derive(Debug, Default)]
struct Voice<T> {
    shaper: T,
    bands: crate::ramp::Levels<10>,
    levels: crate::ramp::Levels<2>,
    selection: crate::stages::Selection<16>,
    noise: crate::noise::Stereo,
    eq: Stack<9, 16>,
    speaker: [Speaker; 2],
    gate: [Gate; 2],
}

impl<T: GatedShaper> Voice<T> {
    fn ready(&self, p: &[f32; 10]) -> bool {
        self.selection.holds(gated_drive(p).1)
    }

    fn reset(&mut self) {
        self.shaper = Default::default();
        self.bands = Default::default();
        self.levels = Default::default();
        self.selection = Default::default();
        self.eq.clear();
        self.noise = Default::default();
        self.speaker = Default::default();
        self.gate = Default::default();
    }

    fn render<const DECORRELATED: bool>(
        &mut self,
        precision: crate::Precision,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
        detector: Option<&[[f64; 2]]>,
    ) {
        let rate = 44100.;
        let scale = crate::math::scale(rate);
        let gains = voicing(params);
        let high = f64::from(params[6]);
        let low = f64::from(params[7]).powf(4.);
        let trim = f64::from(params[9]);
        let (drive, depth) = gated_drive(params);
        let poles = depth.ceil() as usize;
        let threshold = f64::from(params[8]).powf(3.0) / 3.0 + 0.00018;
        let frequency = 0.9 / scale;
        let tuning = 0.618033988749894;
        let quiet = self
            .eq
            .prepare(poles, left, right, |stage| self.shaper.retire(stage));
        if detector.is_none() {
            for (speaker, silent) in self.speaker.iter_mut().zip(quiet) {
                speaker.prepare_at(low, high, left.len(), silent, rate);
            }
        }
        for (left, right) in left.chunks_mut(2).zip(right.chunks_mut(2)) {
            let mut raw = [[0.; 2]; 2];
            let mut automation = [([0.; 10], [0.; 2]); 2];
            for i in 0..left.len() {
                raw[i] = [left[i], right[i]];
                automation[i] = (
                    self.bands.follow(gains, rate),
                    self.levels.follow([drive, trim], rate),
                );
            }
            let targets = automation.each_ref().map(|(gains, [drive, _])| Drive {
                depth,
                drive: *drive,
                gains,
            });
            self.eq.selected::<DECORRELATED>(
                &self.noise,
                [left, right],
                &mut self.selection,
                (rate, frequency, tuning),
                targets,
                |stage, drive, frame| self.shaper.process(stage, drive, frame),
            );
            for i in 0..left.len() {
                let key = if let Some(keys) = detector {
                    // A converted speaker is still prepared per tick.
                    for (speaker, silent) in self.speaker.iter_mut().zip(quiet) {
                        speaker.prepare_at(low, high, 1, silent, rate);
                    }
                    keys[i]
                } else {
                    self.noise.high_gain_input(raw[i][0], raw[i][1])
                };
                for (gate, x) in self.gate.iter_mut().zip(key) {
                    gate.track(x, threshold);
                }
                let frame = [left[i], right[i]];
                let trim = automation[i].1[1];
                let output = std::array::from_fn(|ch| {
                    let sample = self.gate[ch].apply(frame[ch]);
                    self.speaker[ch].process(sample) * trim
                });
                [left[i], right[i]] = if DECORRELATED {
                    self.noise.output_decorrelated(output, precision)
                } else {
                    self.noise.output(output, precision)
                };
            }
        }
    }
}

/// Requested drive and the corresponding number of active stages.
fn gated_drive(controls: &[f32; 10]) -> (f64, f64) {
    let drive = f64::from(controls[0]) + 0.618033988749894;
    (drive, crate::stages::floor_depth(drive * 10.))
}

impl<T: GatedShaper, const DECORRELATED: bool> crate::Kernel<10> for Gated<T, DECORRELATED> {
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            voice: Default::default(),
            clock: crate::resample::Parallel::prepared(c),
        }
    }
    fn reset(&mut self) {
        self.voice.reset();
        self.clock.reset();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        controls: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.clock.start_at_zero(rate);
        if rate == 44_100. {
            self.voice
                .render::<DECORRELATED>(precision, controls, left, right, None);
            return;
        }
        // Keep the raw detector and the control attached to the tick
        // they arrived with. Reconstruct the first frame before pushing
        // the second one, even if both share a guitar stage traversal.
        for (l, r) in left.chunks_mut(2).zip(right.chunks_mut(2)) {
            let mut a = [0.; 2];
            let mut b = [0.; 2];
            let mut keys = [[0.; 2]; 2];
            let mut params = [*controls; 2];
            let mut phase = [0.; 2];
            let mut emitted = [false; 2];
            let mut n = 0;
            for i in 0..l.len() {
                let raw = [l[i], r[i]];
                if let Some(([x, y], (p, key))) = self.clock.capture(raw, [0.; 2], (*controls, raw))
                {
                    emitted[i] = true;
                    a[n] = x;
                    b[n] = y;
                    keys[n] = key;
                    params[n] = p;
                    n += 1;
                }
                phase[i] = self.clock.phase();
            }
            if n == 2
                && params[0].map(f32::to_bits) == params[1].map(f32::to_bits)
                && a.iter()
                    .chain(&b)
                    .all(|x| x.abs() >= crate::noise::DENORMAL_THRESHOLD)
                && self.voice.ready(&params[0])
            {
                self.voice.render::<DECORRELATED>(
                    crate::Precision::Double,
                    &params[0],
                    &mut a,
                    &mut b,
                    Some(&keys),
                );
            } else {
                for j in 0..n {
                    self.voice.render::<DECORRELATED>(
                        crate::Precision::Double,
                        &params[j],
                        &mut a[j..=j],
                        &mut b[j..=j],
                        Some(&keys[j..=j]),
                    );
                }
            }
            let mut tick = 0;
            for i in 0..l.len() {
                if emitted[i] {
                    self.clock.push([a[tick], b[tick]]);
                    tick += 1;
                }
                [l[i], r[i]] = self.clock.reconstruct(phase[i], 0.);
            }
        }
    }
}

/// A fixed-depth guitar stack. Adjacent ticks can share a pass even
/// when the band gains and shaper drives differ between the two ticks.
pub trait FixedDepth: Default + Send {
    type Settings;
    fn reset(&mut self);
    fn tune(scale: f64, controls: &[f32; 10]) -> Self::Settings;
    fn run(
        &mut self,
        precision: crate::Precision,
        scale: f64,
        targets: [&Self::Settings; 2],
        left: &mut [f64],
        right: &mut [f64],
    );
}

#[derive(Debug, Default)]
pub struct Fixed<T>(T);

impl<T: FixedDepth> crate::Kernel<10> for Fixed<T> {
    const GROUP_TICKS: bool = true;
    const GROUP_RUNS: bool = true;
    fn reset(&mut self) {
        self.0.reset();
    }

    #[inline]
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = crate::math::scale(rate);
        let target = T::tune(scale, params);
        self.0.run(precision, scale, [&target; 2], left, right);
    }

    #[inline]
    fn render_runs(
        &mut self,
        rate: f64,
        runs: &[crate::TickRun<10>],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // Save the odd final tick of each run for the next stage pair.
        // Neither shaper state nor dither may advance before the pair.
        let mut odd = None;
        let mut at = 0;
        let scale = crate::math::scale(rate);
        let mut process = |n: usize, targets: [&T::Settings; 2]| {
            let end = at + n;
            self.0.run(
                crate::Precision::Double,
                scale,
                targets,
                &mut left[at..end],
                &mut right[at..end],
            );
            at = end;
        };
        for run in runs {
            let target = T::tune(scale, &run.controls);
            let mut len = run.len;
            if let Some(previous) = odd.take() {
                process(2, [&previous, &target]);
                len -= 1;
            }
            if len >= 2 {
                process(len & !1, [&target; 2]);
            }
            if len & 1 == 1 {
                odd = Some(target);
            }
        }
        if let Some(last) = odd {
            process(1, [&last; 2]);
        }
    }
}

/// One tick of a variable-depth stack. The stage count and drive
/// can follow different control ramps.
#[derive(Clone, Copy, Debug)]
pub struct Drive<'a> {
    pub depth: f64,
    pub drive: f64,
    pub gains: &'a [f64],
}

/// Each stage splits a stereo frame into residual bands. Adjacent poles
/// use the same tuning with independent signal history.
#[derive(Debug)]
pub struct Stack<const N: usize, const STAGES: usize = 20> {
    stages: Box<[[[Pole; 2]; N]]>,
    depth: Depth<STAGES>,
    silence: [SilentFrames; 2],
    skipped: [[usize; 2]; STAGES],
}

impl<const N: usize, const STAGES: usize> Default for Stack<N, STAGES> {
    fn default() -> Self {
        Self {
            stages: vec![[[Pole::default(); 2]; N]; STAGES].into_boxed_slice(),
            depth: Depth::default(),
            silence: Default::default(),
            skipped: [[0; 2]; STAGES],
        }
    }
}
impl<const N: usize, const STAGES: usize> Stack<N, STAGES> {
    pub fn clear(&mut self) {
        self.stages.fill([[Pole::default(); 2]; N]);
        self.depth = Depth::default();
        self.silence = Default::default();
        self.skipped.fill([0; 2]);
    }

    /// The fixed Deluxe2 banks can cancel completely at neutral settings
    /// while their slowest residual poles still hold signal. Preserve the
    /// first 2048 design frames, then discharge both pole coordinates per
    /// silent channel. Ramp in the damping over 64 frames for audible
    /// tails. A faster release than the bypassed banks is needed because
    /// these histories keep driving up to 14 active nonlinear stages.
    /// Both models run on their 44.1 kHz design grid. Call instead of
    /// [`Self::prepare`] on fixed-depth banks.
    #[inline]
    pub fn discharge(&mut self, input: [f64; 2]) {
        for (ch, x) in input.into_iter().enumerate() {
            let age = self.silence[ch].advance(x);
            if (1..=1536).contains(&age) {
                let gain = if age == 1536 {
                    0.
                } else {
                    1. - age.min(64) as f64 / 2048.
                };
                for stage in &mut self.stages {
                    for band in stage {
                        band[ch].attenuate(gain);
                    }
                }
            }
        }
    }

    /// Stagger successive frames by a stage so their pole recurrences
    /// can run independently. Each stage still sees both frames in order.
    /// The two Deluxe2 models shape before the split and use decorrelated
    /// guards. ChimeyDeluxe compresses after each split.
    /// A discharge affects all stages at a particular frame, so use the
    /// original sample order whenever a channel may be decaying.
    #[inline]
    pub fn paired<
        const DELUXE2: bool,
        const DECORRELATED: bool,
        F: FnMut(usize, usize, [f64; 2]) -> [f64; 2],
    >(
        &mut self,
        noise: &crate::noise::Stereo,
        left: &mut [f64],
        right: &mut [f64],
        count: usize,
        (gains, frequency, tuning): ([&[f64]; 2], f64, f64),
        mut shape: F,
    ) {
        // Preview the same guards used on input. The output pass below
        // advances the original generators exactly once for each frame.
        let mut seeds = noise.clone();
        if count == 0
            || left.len() == 1
            || (DELUXE2
                && left
                    .iter()
                    .chain(right.iter())
                    .any(|x| x.abs() < crate::noise::DENORMAL_THRESHOLD))
        {
            for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
                if DELUXE2 {
                    self.discharge([*l, *r]);
                }
                let mut frame = seeds.high_gain_input(*l, *r);
                for stage in 0..count {
                    if DELUXE2 {
                        frame = shape(stage, i & 1, frame);
                    }
                    frame = self.equalize(stage, frame, gains[i & 1], frequency, tuning);
                    if !DELUXE2 {
                        frame = shape(stage, i & 1, frame);
                    }
                }
                [*l, *r] = frame;
                if DECORRELATED {
                    seeds.advance_decorrelated();
                } else {
                    seeds.advance();
                }
            }
            return;
        }
        if DELUXE2 {
            self.silence = Default::default();
        }
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            [*l, *r] = seeds.high_gain_input(*l, *r);
            if DECORRELATED {
                seeds.advance_decorrelated();
            } else {
                seeds.advance();
            }
        }
        let step = |eq: &mut Self, stage: usize, lane: usize, mut frame, shape: &mut F| {
            if DELUXE2 {
                frame = shape(stage, lane, frame);
            }
            frame = eq.equalize(stage, frame, gains[lane], frequency, tuning);
            if !DELUXE2 {
                frame = shape(stage, lane, frame);
            }
            frame
        };
        for (l, r) in left.chunks_mut(2).zip(right.chunks_mut(2)) {
            let mut x = step(self, 0, 0, [l[0], r[0]], &mut shape);
            if l.len() == 1 {
                for stage in 1..count {
                    x = step(self, stage, 0, x, &mut shape);
                }
                [l[0], r[0]] = x;
                continue;
            }
            let mut y = [l[1], r[1]];
            for stage in 1..count {
                if DELUXE2 {
                    x = shape(stage, 0, x);
                    y = shape(stage - 1, 1, y);
                }
                let mut sum_x = [0.; 2];
                let mut sum_y = [0.; 2];
                let mut f = frequency;
                let (previous, current) = self.stages.split_at_mut(stage);
                let earlier = &mut current[0];
                let later = &mut previous[stage - 1];
                for i in 0..N {
                    for ch in 0..2 {
                        let a = earlier[i][ch].filter(x[ch], f);
                        let b = later[i][ch].filter(y[ch], f);
                        sum_x[ch] += (x[ch] - a) * gains[0][i];
                        sum_y[ch] += (y[ch] - b) * gains[1][i];
                        x[ch] = a;
                        y[ch] = b;
                    }
                    f *= tuning;
                }
                x = std::array::from_fn(|ch| sum_x[ch] + x[ch] * gains[0][N]);
                y = std::array::from_fn(|ch| sum_y[ch] + y[ch] * gains[1][N]);
                if !DELUXE2 {
                    x = shape(stage, 0, x);
                    y = shape(stage - 1, 1, y);
                }
            }
            [l[0], r[0]] = x;
            [l[1], r[1]] = step(self, count - 1, 1, y, &mut shape);
        }
    }

    /// Run adjacent guitar frames through a common number of stages.
    /// Each stage owns its shaper and sees the earlier frame first.
    /// A depth fade can use several intermediate outputs, so save those
    /// only for an active fade. If the two depths need different stage
    /// counts, keep the ordinary frame order.
    #[inline]
    pub fn selected<const DECORRELATED: bool>(
        &mut self,
        noise: &crate::noise::Stereo,
        [left, right]: [&mut [f64]; 2],
        selection: &mut crate::stages::Selection<STAGES>,
        (rate, frequency, tuning): (f64, f64, f64),
        controls: [Drive<'_>; 2],
        mut shape: impl FnMut(usize, f64, [f64; 2]) -> [f64; 2],
    ) {
        let mut seeds = noise.clone();
        let mut advance = || {
            if DECORRELATED {
                seeds.advance_decorrelated();
            } else {
                seeds.advance();
            }
            seeds.clone()
        };
        if left.len() == 2 {
            let gains = controls.map(|c| c.gains);
            let [a, b] = controls.map(|c| c.depth);
            if selection.holds(a) && a == b {
                return self.paired::<false, DECORRELATED, _>(
                    noise,
                    left,
                    right,
                    a as usize,
                    (gains, frequency, tuning),
                    |stage, lane, x| shape(stage, controls[lane].drive, x),
                );
            }
            let mut preview = selection.clone();
            let stages = preview.fractional(a, rate);
            if preview.fractional(b, rate) == stages {
                let input = [
                    noise.high_gain_input(left[0], right[0]),
                    advance().high_gain_input(left[1], right[1]),
                ];
                let mut taps = [[[0.; 2]; STAGES]; 2];
                self.paired::<false, DECORRELATED, _>(
                    noise,
                    left,
                    right,
                    stages,
                    (gains, frequency, tuning),
                    |stage, lane, x| {
                        let y = shape(stage, controls[lane].drive, x);
                        taps[lane][stage] = y;
                        y
                    },
                );
                for i in 0..2 {
                    [left[i], right[i]] = selection.process_fractional(
                        controls[i].depth,
                        rate,
                        input[i],
                        |stage, _, _| taps[i][stage],
                    );
                }
                return;
            }
        }
        for (lane, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let c = controls[lane];
            let frame = if lane == 0 {
                noise.high_gain_input(*l, *r)
            } else {
                advance().high_gain_input(*l, *r)
            };
            [*l, *r] = selection.process_fractional(c.depth, rate, frame, |stage, x, _| {
                let x = self.equalize(stage, x, c.gains, frequency, tuning);
                shape(stage, c.drive, x)
            });
        }
    }

    /// Models with variable depth call this once per block,
    /// including blocks with zero stages. Retire any associated shaper state
    /// at the same time as the band histories. Return the silent frames
    /// beyond the original tail so the speaker can use the same clock.
    pub fn prepare(
        &mut self,
        count: usize,
        left: &[f64],
        right: &[f64],
        mut retire: impl FnMut(usize),
    ) -> [usize; 2] {
        let previous = self.depth.active_count();
        self.depth.advance(count, left.len(), |stage| {
            self.stages[stage] = [[Pole::default(); 2]; N];
            self.skipped[stage] = [0; 2];
            retire(stage);
        });
        // One frame at high drive can keep reopening a stage before it
        // expires. Accumulate missed decay and apply it once on return.
        for stage in previous..count {
            self.resume(stage);
        }
        let quiet = [
            self.silence[0].count_block(left),
            self.silence[1].count_block(right),
        ];
        for (ch, elapsed) in quiet.into_iter().enumerate() {
            if elapsed > 0 {
                for stage in &mut self.skipped[count..] {
                    stage[ch] = stage[ch].saturating_add(elapsed);
                }
            }
        }
        quiet
    }

    fn resume(&mut self, stage: usize) {
        for (ch, frames) in std::mem::take(&mut self.skipped[stage])
            .into_iter()
            .enumerate()
        {
            if frames == 0 {
                continue;
            }
            // Longer gaps were already cleared by Depth::advance.
            let gain = release_gain(frames);
            for pair in &mut self.stages[stage] {
                pair[ch].attenuate(gain);
            }
        }
    }

    #[inline]
    pub fn equalize(
        &mut self,
        stage: usize,
        frame: [f64; 2],
        gains: &[f64],
        frequency: f64,
        tuning: f64,
    ) -> [f64; 2] {
        self.shape(stage, frame, gains, frequency, tuning, |_, _, x| x)
    }

    /// Shape each partial sum before adding the next band. The final
    /// gain applies to the low-frequency remainder after all N splits.
    #[inline]
    pub fn shape(
        &mut self,
        stage: usize,
        mut frame: [f64; 2],
        gains: &[f64],
        mut frequency: f64,
        tuning: f64,
        mut shape: impl FnMut(usize, usize, f64) -> f64,
    ) -> [f64; 2] {
        let mut sum = [0.0; 2];
        for (band, (pair, &gain)) in self.stages[stage].iter_mut().zip(gains).enumerate() {
            for ch in 0..2 {
                let low = pair[ch].filter(frame[ch], frequency);
                sum[ch] = shape(ch, band, sum[ch] + (frame[ch] - low) * gain);
                frame[ch] = low;
            }
            frequency *= tuning;
        }
        std::array::from_fn(|ch| sum[ch] + frame[ch] * gains[N])
    }
}

#[derive(Debug)]
pub struct Deluxe<const N: usize> {
    pub drive: f64,
    pub pad: f64,
    pub gains: [f64; N],
}

impl Deluxe<13> {
    /// PointyDeluxe and PunchyDeluxe use the strongest band for drive.
    pub fn from_bands(params: &[f32; 10]) -> Self {
        let mut gains = [1.0; 13];
        let mut drive: f64 = 1.0;
        let mut pad: f64 = 1.0;
        for (gain, &control) in gains[1..11].iter_mut().zip(params) {
            *gain = (f64::from(control) * 2.0).sqrt();
            drive = drive.max(*gain);
            pad = pad.min(*gain);
        }
        gains[0] = ((1.0 + gains[1]) * 0.5).min(gains[1]);
        Self {
            gains,
            drive,
            pad: pad.sqrt(),
        }
    }
}

impl Deluxe<15> {
    /// Both second-generation models tilt the bands from the first updated
    /// gain. They differ in how the top control sets the starting point.
    pub fn tilted(params: &[f32; 10], top: f64) -> Self {
        let mut gains = [1.0; 15];
        let step = (f64::from(params[9]) + 0.5 - top) * 0.1;
        gains[1] = (top + step).max(0.0);
        for j in 2..15 {
            gains[j] = (gains[1] + step * j as f64).max(0.0);
        }
        let mut drive = gains[1];
        for (gain, &control) in gains[2..10].iter_mut().zip(&params[1..9]) {
            *gain *= f64::from(control) + 0.5;
            drive = drive.max(*gain);
        }
        let pad = if drive > 1.0 {
            (1.0 / drive).sqrt()
        } else {
            1.0
        };
        Self { drive, pad, gains }
    }
}
pub fn voicing(params: &[f32; 10]) -> [f64; 10] {
    let mut gains = [0.0; 10];
    for (gain, &control) in gains.iter_mut().step_by(2).zip(&params[1..6]) {
        *gain = (f64::from(control) * 2.0).sqrt();
    }
    for i in (1..9).step_by(2) {
        gains[i] = (gains[i - 1] + gains[i + 1]) * 0.5;
    }
    gains[9] = gains[8];
    gains
}

#[derive(Debug, Default)]
pub struct Speaker {
    low: Bank,
    high: Bank,
}

impl Speaker {
    /// Use the silent-frame count returned for this channel by [`Stack::prepare`].
    pub fn prepare(&mut self, low: f64, high: f64, frames: usize, quiet: usize) {
        self.prepare_at(low, high, frames, quiet, 44100.);
    }

    pub fn prepare_at(&mut self, low: f64, high: f64, frames: usize, quiet: usize, rate: f64) {
        self.low.prepare_at(low, frames, quiet, rate);
        self.high.prepare_at(high, frames, quiet, rate);
    }

    #[inline]
    pub fn process(&mut self, x: f64) -> f64 {
        let (treble, _) = self.low.split(x);
        self.high.split(treble).1
    }
}

pub use crate::gate::ZeroCrossing as Gate;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_gate_lets_speaker_tails_reach_zero_without_subnormals() {
        let mut speaker = Speaker::default();
        speaker.prepare(0.0625, 0.8, 32769, 0);
        speaker.process(0.5);
        let mut sample = 0.0;
        for _ in 0..32_768 {
            sample = speaker.process(0.0);
            assert!(!sample.is_subnormal());
        }
        assert_eq!(sample, 0.0);
    }

    #[test]
    fn dormant_speaker_poles_do_not_replay_old_audio_on_silence() {
        for reduced in [0.25, 0.0] {
            let mut speaker = Speaker::default();
            speaker.prepare(0., 0.75, 256, 0);
            for _ in 0..256 {
                speaker.process(0.25);
            }
            speaker.prepare(0., reduced, 16_384, 16_384 - crate::stages::HISTORY_FRAMES);
            for _ in 0..16_384 {
                speaker.process(0.0);
            }
            speaker.prepare(0., 0.75, 128, 128);
            let peak = (0..128)
                .map(|_| speaker.process(0.0).abs())
                .fold(0.0_f64, f64::max);
            assert!(peak < 1e-8, "reopened at {reduced}: {peak}");
        }
    }

    #[test]
    fn stack_clear_keeps_storage_and_erases_channel_history() {
        let mut stack = Stack::<2, 3>::default();
        let address = stack.stages.as_ptr();
        let gains = [0.3, 0.7, 1.0];

        let impulse = [0.0, 1.0];
        let first = stack.equalize(2, impulse, &gains, 0.8, 0.65);
        let [left, right] = stack.equalize(2, [0.0; 2], &gains, 0.8, 0.65);
        assert_eq!(left, 0.0);
        assert_ne!(right, 0.0);
        stack.clear();
        assert_eq!(stack.stages.as_ptr(), address);
        assert_eq!(stack.equalize(2, impulse, &gains, 0.8, 0.65), first);
    }

    #[test]
    fn intermittent_drive_releases_only_the_channel_without_input() {
        let mut stack = Stack::<1, 1>::default();
        let gains = [0., 1.];
        stack.prepare(1, &[1.], &[1.], |_| {});
        stack.equalize(0, [1.; 2], &gains, 0.5, 0.5);
        let mut live_pole = stack.stages[0][0][1];
        // Keep the right input live while bypassing the sole stage.
        for _ in 0..5 {
            stack.prepare(0, &[0.; 1023], &[0.1; 1023], |_| {});
            stack.prepare(1, &[0.], &[0.1], |_| {
                panic!("brief bypass must keep history")
            });
            stack.equalize(0, [0.; 2], &gains, 0.5, 0.5);
            live_pole.filter(0., 0.5);
        }
        let [quiet, live] = stack.equalize(0, [0.; 2], &gains, 0.5, 0.5);
        let unchanged = live_pole.filter(0., 0.5);
        assert_ne!(unchanged, 0.);
        assert_eq!(live, unchanged);
        assert!(quiet.abs() < live.abs() * 1e-8);
    }

    #[test]
    fn variable_depth_pairs_keep_individual_gains_and_stage_memories() {
        use crate::stages::Selection;
        fn check<const DECORRELATED: bool>() {
            let mut pair = Stack::<3, 5>::default();
            let mut reference = Stack::<3, 5>::default();
            let mut a = Selection::<5>::default();
            let mut b = Selection::<5>::default();
            let mut seeds = crate::noise::Stereo { left: 1, right: 1 };
            let mut actual = [[0.; 2]; 5];
            let mut expected = actual;
            let shape = |last: &mut [f64; 2], drive: f64, input: [f64; 2]| {
                let old = std::mem::replace(last, input);
                std::array::from_fn(|ch| (drive * input[ch] - 0.18 * old[ch]).tanh())
            };
            for k in 0usize..512 {
                let mut l = [if k % 3 == 0 { -0. } else { 0.11 }, -0.22];
                let mut r = [0.33, if k % 7 == 0 { 0. } else { -0.44 }];
                let gains = [[0.8, 0.9, 1.2, 0.7], [1., 1.25, 0.7, 0.5]];
                let depths = [0., 4., 1.25, 5., 0.9, 2., 0.];
                let controls = [0, 1].map(|i| Drive {
                    depth: depths[((k * 2 + i) / 121) % depths.len()],
                    drive: 0.9 + i as f64 * 0.15,
                    gains: &gains[i],
                });
                let raw = [l, r];
                pair.selected::<DECORRELATED>(
                    &seeds,
                    [&mut l, &mut r],
                    &mut a,
                    (44100., 0.92, 0.63),
                    controls,
                    |stage, drive, frame| shape(&mut actual[stage], drive, frame),
                );
                for (i, c) in controls.into_iter().enumerate() {
                    let input = seeds.high_gain_input(raw[0][i], raw[1][i]);
                    let output = b.process_fractional(c.depth, 44100., input, |stage, x, _| {
                        let x = reference.equalize(stage, x, c.gains, 0.92, 0.63);
                        shape(&mut expected[stage], c.drive, x)
                    });
                    assert_eq!([l[i], r[i]].map(f64::to_bits), output.map(f64::to_bits));
                    if DECORRELATED {
                        seeds.advance_decorrelated();
                    } else {
                        seeds.advance();
                    }
                }
                assert_eq!(actual, expected);
            }
        }
        check::<false>();
        check::<true>();
    }

    #[test]
    fn converted_gates_keep_raw_detectors_and_individual_speaker_ticks() {
        use crate::{Kernel, Precision, Preparation};
        #[derive(Default)]
        struct Soft;
        impl GatedShaper for Soft {
            fn process(&mut self, _: usize, drive: f64, frame: [f64; 2]) -> [f64; 2] {
                frame.map(|x| (drive * x).tanh())
            }
        }
        for rate in [47952.048, 48000., 96000., 192000.] {
            let mut grouped = Gated::<Soft, true>::prepared(Preparation::new(rate));
            let mut serial = Gated::<Soft, true>::prepared(Preparation::new(rate));
            for k in 0..32 {
                let mut controls = [0.5; 10];
                controls[0] = if k < 12 { 0.21 } else { 0.32 };
                controls[8] = if k < 16 { 0.37 } else { 0.81 };
                let mut l: [f64; 31] = std::array::from_fn(|i| {
                    if (i + k) % 11 == 0 {
                        0.
                    } else {
                        0.2 * ((i + k) as f64).cos()
                    }
                });
                let mut r = l.map(|x| x * 0.23);
                let (mut x, mut y) = (l, r);
                grouped.render(Precision::Double, rate, &controls, &mut l, &mut r);
                for i in 0..x.len() {
                    serial.render(
                        Precision::Double,
                        rate,
                        &controls,
                        &mut x[i..=i],
                        &mut y[i..=i],
                    );
                }
                assert_eq!(x.map(f64::to_bits), l.map(f64::to_bits));
                assert_eq!(y.map(f64::to_bits), r.map(f64::to_bits));
            }
        }
    }

    #[test]
    fn fixed_cascades_preserve_stage_history_and_release_on_odd_blocks() {
        fn compare<const DELUXE2: bool>() {
            const STAGES: usize = 5;
            let mut serial = Stack::<3, STAGES>::default();
            let mut batched = Stack::<3, STAGES>::default();
            let mut expected = [[0.; 2]; STAGES];
            let mut actual = expected;
            let mut seeds = crate::noise::Stereo { left: 1, right: 1 };
            let gains = [1.2, 0.75, 1.1, 0.5];
            let shape = |last: &mut [f64; 2], input: [f64; 2]| {
                let prior = std::mem::replace(last, input);
                std::array::from_fn(|ch| input[ch] * 0.75 - prior[ch] * 0.25)
            };
            for (len, quiet) in [
                (17, false),
                (1, false),
                (32, false),
                (3639, true),
                (11, false),
            ] {
                let mut left: Vec<f64> = (0..len)
                    .map(|i| if quiet { 0. } else { (i as f64 + 0.25).sin() })
                    .collect();
                let mut right: Vec<f64> = (0..len).map(|i| (i as f64).cos()).collect();
                let raw = (left.clone(), right.clone());
                batched.paired::<DELUXE2, DELUXE2, _>(
                    &seeds,
                    &mut left,
                    &mut right,
                    STAGES,
                    ([&gains; 2], 0.91, 0.62),
                    |stage, _, frame| shape(&mut actual[stage], frame),
                );
                for i in 0..len {
                    let input = [raw.0[i], raw.1[i]];
                    if DELUXE2 {
                        serial.discharge(input);
                    }
                    let mut frame = seeds.high_gain_input(input[0], input[1]);
                    for (stage, history) in expected.iter_mut().enumerate() {
                        if DELUXE2 {
                            frame = shape(history, frame);
                        }
                        frame = serial.equalize(stage, frame, &gains, 0.91, 0.62);
                        if !DELUXE2 {
                            frame = shape(history, frame);
                        }
                    }
                    assert_eq!(
                        frame.map(f64::to_bits),
                        [left[i], right[i]].map(f64::to_bits)
                    );
                    if DELUXE2 {
                        seeds.advance_decorrelated();
                    } else {
                        seeds.advance();
                    }
                }
            }
        }
        compare::<true>();
        compare::<false>();
    }

    #[test]
    fn fixed_stack_preserves_the_attack_and_live_lane_during_discharge() {
        let mut stack = Stack::<1, 1>::default();
        let mut comparison = Pole::default();
        for frame in 0..=3584 {
            let input = if frame == 0 { 0.25 } else { 0. };
            stack.discharge([input, 0.25]);
            let [quiet, live] = stack.equalize(0, [input; 2], &[0., 1.], 0.0005, 1.);
            let unchanged = comparison.filter(input, 0.0005);
            assert_eq!(live, unchanged);
            if frame <= crate::stages::HISTORY_FRAMES {
                assert_eq!(quiet, unchanged);
            }
            if frame == 3584 {
                assert_ne!(live, 0.);
                assert_eq!(quiet, 0.);
            }
        }
    }

    #[test]
    fn tilted_bands_use_the_updated_first_gain() {
        let mut params = [0.5; 10];
        params[9] = 1.0;
        let voicing = Deluxe::tilted(&params, 1.0);
        assert_eq!(voicing.gains[1], 1.05);
        assert_eq!(voicing.gains[2], 1.05 + 0.05 * 2.0);
    }
}
