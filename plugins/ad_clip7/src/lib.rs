//! ADClip7 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{
        self,
        clock::{Clock, STEPS},
    },
    math, noise,
    ramp::Crossfade,
};
use metadata::MODES;

type Smoothed =
    airwindows_dsp::ramp::Continuous<State, 4, 0b0111, airwindows_dsp::ramp::Reversible<0b0101>>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

// The enhancement network has 70 stereo taps per visit. Bound
// visits per second, not per host sample. Thirteen phases support
// 12/11 at 48 kHz, 13/6 at 96 kHz and 13/3 at 192 kHz.
// Leave a rounding margin for the last 1224 + 127 tick tap.
const PHASES: usize = 13;
const HISTORY: usize = 1352 * (PHASES + 1);
const TAPS: [usize; 32] = [
    127, 113, 109, 107, 103, 101, 97, 89, 83, 79, 73, 71, 67, 61, 59, 53, 47, 43, 41, 37, 31, 29,
    23, 19, 17, 13, 11, 7, 5, 3, 2, 1,
];
struct Settings {
    gain: f64,
    softness: f64,
    mode: (usize, usize, f64),
    enhance: f64,
    adjust: f64,
    calibration: f64,
    subs: f64,
}
struct Phase {
    previous: Stereo,
    ceiling: Stereo,
    low: Stereo,
    filters: [Stereo; 2],
}
impl Default for Phase {
    fn default() -> Self {
        Self {
            previous: [0.; 2],
            ceiling: [0.99; 2],
            low: [0.; 2],
            filters: [[0.; 2]; 2],
        }
    }
}
#[inline]
fn signed_sine(x: f64, gain: f64) -> f64 {
    let angle = x.abs() * gain;
    // Below 2^-27, |angle - sin(angle)| <= angle^3/6 is less
    // than half an ulp. This includes silent enhancement taps.
    let magnitude = if angle < 1.0 / 134_217_728. {
        angle
    } else {
        angle.sin()
    };
    if x > 0.0 { magnitude } else { -magnitude }
}
impl Phase {
    #[inline]
    fn bass(&mut self, s: &Settings) {
        if self.low == [0.; 2] && self.filters == [[0.; 2]; 2] {
            self.low = [-0.; 2];
            return;
        }
        if s.enhance == 0. {
            self.filters = self.filters.map(|p| p.map(math::release));
            self.low = self.filters[1].map(|v| signed_sine(v, 1.) * 2.);
            return;
        }
        self.low = self.low.map(|v| signed_sine(v, s.softness));
        for filter in &mut self.filters {
            for (state, x) in filter.iter_mut().zip(self.low) {
                *state = math::one_pole(*state, x, s.calibration);
            }
            self.low = filter.map(|v| signed_sine(v, 1.0));
        }
        self.low = self.low.map(|v| v * 2.);
    }

    #[inline]
    fn process(&mut self, input: Stereo, high: Stereo, s: &Settings) -> Stereo {
        let mut x = input.map(|v| v * s.gain);
        let excess = std::array::from_fn(|i| (x[i].abs() - self.ceiling[i]).max(0.0));
        self.bass(s);
        if s.enhance > 0. {
            for i in 0..2 {
                x[i] += high[i] * (1. - (x[i] * (1. - s.softness)).abs());
                x[i] += self.low[i] * s.enhance * (1. - (x[i] * s.softness).abs());
            }
        }
        for (i, x) in x.into_iter().enumerate() {
            let ceiling = &mut self.ceiling[i];
            if x.abs() > *ceiling && *ceiling > 0.9 {
                *ceiling -= 0.01;
            }
            if *ceiling < 0.99 {
                *ceiling += 1e-5;
            }
            // Below the ceiling softening can only change the older
            // sample, which this processor has already emitted.
            self.previous[i] = if x.abs() <= *ceiling {
                x
            } else {
                clip::soften_pair(self.previous[i], x, *ceiling, s.softness, || {}).1
            };
        }
        excess
    }

    fn output(&self, high: Stereo, excess: Stereo, s: &Settings) -> Stereo {
        std::array::from_fn(|i| {
            let route = |mode| match mode {
                2 => self.previous[i] / s.gain,
                3 => excess[i] + high[i] + self.low[i],
                _ => self.previous[i],
            };
            let clipped = |m| route(m).clamp(-self.ceiling[i], self.ceiling[i]);
            let (a, b, mix) = s.mode;
            if a == b {
                clipped(a)
            } else {
                clipped(a) * (1. - mix) + clipped(b) * mix
            }
        })
    }
}
type Frame = [f32; 2];
type Stereo = [f64; 2];

// The next write follows the newest excess sample. Mirror just the
// leading phase group so a tap can read a contiguous window across wrap.
struct Excess {
    frames: Box<[Frame]>,
    write: usize,
}
impl Excess {
    fn new(capacity: usize) -> Self {
        Self {
            frames: vec![[0.; 2]; capacity + PHASES - 1].into_boxed_slice(),
            write: 0,
        }
    }
    fn capacity(&self) -> usize {
        self.frames.len() - (PHASES - 1)
    }

    fn reset(&mut self) {
        self.frames.fill([0.; 2]);
        self.write = 0;
    }

    #[inline]
    fn window<const N: usize>(&self, age: usize) -> &[Frame; N] {
        let capacity = self.capacity();
        let start = self.write + capacity - 1 - age;
        let start = if start >= capacity {
            start - capacity
        } else {
            start
        };
        self.frames[start..]
            .first_chunk::<N>()
            .expect("mirrored phase window")
    }

    #[inline]
    fn push(&mut self, frame: Frame) {
        let capacity = self.capacity();
        self.frames[self.write] = frame;
        if self.write < PHASES - 1 {
            self.frames[self.write + capacity] = frame;
        }
        self.write += 1;
        if self.write == capacity {
            self.write = 0;
        }
    }
}

#[derive(Default)]
struct Taps {
    treble: [usize; 6],
    bass: [[usize; 32]; 2],
}

impl Taps {
    // The long banks are physical delays. Locate every tap separately
    // so a fractional tick error does not accumulate over 1351 ticks.
    fn new(rate: f64, steps: usize) -> Self {
        let scale = rate.clamp(44100., 192000.) / 44100. * steps as f64;
        let age = |n: usize| (n as f64 * scale).round() as usize - 1;
        Self {
            treble: std::array::from_fn(|i| age(i + 1)),
            bass: [612, 1224].map(|base| TAPS.map(|n| age(base + n))),
        }
    }

    #[inline]
    fn bank<const N: usize, const SUBTRACT: bool>(
        ages: &[usize; 32],
        history: &Excess,
        low: &mut [Stereo],
        quiet: usize,
        subs: f64,
    ) {
        for frame in &mut low[..N] {
            *frame = frame.map(|x| x * subs);
        }
        if quiet <= ages[0] {
            // Ages descend. A quiet suffix is entirely zero across all
            // lanes, since each lane after the first reads a younger tap.
            let used = if quiet > ages[31] {
                ages.partition_point(|&age| age >= quiet)
            } else {
                ages.len()
            };
            for &age in &ages[..used] {
                let samples = history.window::<N>(age);
                for (pair, frame) in low[..N].iter_mut().zip(samples) {
                    for (value, &sample) in pair.iter_mut().zip(frame) {
                        if SUBTRACT {
                            *value -= f64::from(sample);
                        } else {
                            *value += f64::from(sample);
                        }
                    }
                }
            }
            if !SUBTRACT && used < ages.len() {
                // Preserve the sign of a zero left by an empty sum.
                for frame in &mut low[..N] {
                    *frame = frame.map(|x| x + 0.);
                }
            }
        }
        for frame in &mut low[..N] {
            *frame = frame.map(|x| x * subs);
        }
    }

    // In q substeps, the shortest tap is p = round(q * rate/44100)
    // substeps behind the input. Since p >= q, every read precedes all
    // writes from this host frame. Each lane sees its own tap sequence.
    fn read<const N: usize>(
        &self,
        history: &Excess,
        low: &mut [Stereo; PHASES],
        high: &mut [Stereo; PHASES],
        s: &Settings,
        quiet: usize,
    ) {
        let mut lanes: [Stereo; N] = std::array::from_fn(|i| low[i]);
        Self::bank::<N, true>(&self.bass[0], history, &mut lanes, quiet, s.subs);
        Self::bank::<N, false>(&self.bass[1], history, &mut lanes, quiet, s.subs);
        low[..N].copy_from_slice(&lanes);
        if quiet > self.treble[5] {
            high[..N].fill([-0.; 2]);
            return;
        }
        let taps = self.treble.map(|age| history.window::<N>(age));
        for (offset, sign) in [1.84_f64 * 2.7, 1.84 * 1.9, 1.84]
            .into_iter()
            .zip([-1.0, 1.0, -1.0])
        {
            let index = offset as usize;
            let fraction = offset.fract();
            for (i, pair) in high[..N].iter_mut().enumerate() {
                for (ch, x) in pair.iter_mut().enumerate() {
                    let [a, b, c] = std::array::from_fn(|j| taps[index - 1 + j][i][ch]);
                    *x += sign * f64::from(a) * (1.0 - fraction);
                    *x += sign * f64::from(b);
                    *x += sign * f64::from(c) * fraction;
                    *x -= sign * f64::from((a - b - (b - c)) / 50.0);
                    *x *= s.adjust;
                }
            }
        }
        for pair in &mut high[..N] {
            *pair = pair.map(|v| signed_sine(v, 1.0 - s.softness));
        }
    }
}

struct State {
    pristine: bool,
    history: Excess,
    quiet: usize,
    taps: Taps,
    phase: usize,
    clock: Clock<PHASES>,
    phases: [Phase; PHASES],
    fade: Crossfade<usize>,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self::prepared(airwindows_dsp::Preparation::default())
    }
}
impl Kernel<4> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        let mut clock = Clock::<PHASES>::default();
        let (taps, capacity) = if let Some(rate) = c.rate() {
            // Fixed activations need only their oldest actual read. The
            // changing-rate entry point keeps the full clock range.
            clock.prepare(rate);
            let taps = Taps::new(rate, clock.steps());
            let length = taps.bass[1][0] + 1;
            (taps, length)
        } else {
            (Taps::default(), HISTORY)
        };
        Self {
            pristine: true,
            history: Excess::new(capacity),
            quiet: HISTORY,
            taps,
            phase: 0,
            clock,
            phases: std::array::from_fn(|_| Default::default()),
            fade: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.history.reset();
        self.quiet = HISTORY;
        self.pristine = true;
        self.phases = std::array::from_fn(|_| Default::default());
        self.phase = 0;
        self.clock.reset();
        self.fade = Default::default();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost, control_soften, control_enhance, control_mode] = params;
        if self.clock.prepare(sample_rate) {
            self.history.reset();
            self.quiet = HISTORY;
            self.pristine = true;
            self.taps = Taps::new(sample_rate, self.clock.steps());
            self.phases = std::array::from_fn(|_| Default::default());
            self.phase = 0;
        }
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
        let input_gain = f64::powf(10.0, f64::from(control_boost) * 18.0 / 20.0);
        let softness = f64::from(control_soften) * fp_new;

        let lift = 0.307 * f64::from(control_enhance);
        let calibration = 0.796 * f64::from(control_enhance) / 53.0;
        let mut settings = Settings {
            gain: input_gain,
            softness,
            mode: (0, 0, 0.),
            enhance: airwindows_dsp::ramp::engagement(f64::from(control_enhance)),
            adjust: lift.powf(3.0) * 0.416,
            calibration,
            subs: 0.81 + calibration * 2.0,
        };
        let mode = MODES.index(control_mode) + 1;
        let spacing = self.clock.phases();
        let read = match self.clock.steps() {
            1 => Taps::read::<1>,
            3 => Taps::read::<3>,
            6 => Taps::read::<6>,
            11 => Taps::read::<11>,
            _ => Taps::read::<PHASES>,
        };
        let mut frames = [[0.; 2]; STEPS];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            settings.mode = self.fade.advance(mode, sample_rate);
            let mut out = [0.; 2];
            let inputs = self.clock.samples(dry, &mut frames);
            if self.pristine {
                // Before the first overload the detector stays at 0.99,
                // both filters have zero input and there is no excess to
                // record. Preserve the prior input in every phase for the
                // first soft-clipping transition.
                if inputs
                    .iter()
                    .all(|pair| pair.iter().all(|x| (x * settings.gain).abs() <= 0.99))
                {
                    for (i, pair) in inputs.iter().enumerate() {
                        let phase = &mut self.phases[self.phase];
                        phase.previous = pair.map(|x| x * settings.gain);
                        if i + 1 == inputs.len() {
                            out = phase.output([0.; 2], [0.; 2], &settings);
                        }
                        self.phase += 1;
                        if self.phase == spacing {
                            self.phase = 0;
                        }
                    }
                    [*l, *r] = self.noise.output(out, precision);
                    continue;
                }
                self.pristine = false;
            }
            let mut low = [[0.; 2]; PHASES];
            let mut high = [[0.; 2]; PHASES];
            if settings.enhance > 0. {
                let mut phase = self.phase;
                for pair in &mut low[..inputs.len()] {
                    *pair = self.phases[phase].low;
                    phase += 1;
                    if phase == spacing {
                        phase = 0;
                    }
                }
                // Common clock widths give the optimizer independent sums
                // without unrolling the tap loop or reordering feedback.
                read(
                    &self.taps,
                    &self.history,
                    &mut low,
                    &mut high,
                    &settings,
                    self.quiet,
                );
            }
            for (i, input) in inputs.iter().enumerate() {
                let phase = &mut self.phases[self.phase];
                if settings.enhance > 0. {
                    phase.low = low[i];
                }
                let [over_l, over_r] = phase.process(*input, high[i], &settings);
                if i + 1 == inputs.len() {
                    out = phase.output(high[i], [over_l, over_r], &settings);
                }
                self.phase += 1;
                if self.phase == spacing {
                    self.phase = 0;
                }
                self.quiet = if over_l == 0. && over_r == 0. {
                    self.quiet.saturating_add(1)
                } else {
                    0
                };
                self.history
                    .push([over_l, over_r].map(|x| x.min(f64::from(f32::MAX) * 0.5) as f32));
            }
            [*l, *r] = self.noise.output(out, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_suffix_preserves_history_and_signed_zero() {
        let mut history = Excess::new(1024);
        let ages = TAPS.map(|n| 13 + n);
        for t in 0..2048 {
            history.push([0.27, 0.13]);
            if t % 137 != 0 {
                continue;
            }
            for quiet in 0..ages[0] {
                let mut a = [[-0., -0.25]; 11];
                let mut b = a;
                Taps::bank::<11, false>(&ages, &history, &mut a, 0, 0.83);
                Taps::bank::<11, false>(&ages, &history, &mut b, quiet, 0.83);
                assert_eq!(
                    a.map(|f| f.map(f64::to_bits)),
                    b.map(|f| f.map(f64::to_bits))
                );
                history.push([0.; 2]);
            }
        }
        let boundary = 1.0_f64 / 134_217_728.;
        for x in [
            0.,
            f64::MIN_POSITIVE,
            boundary.next_down(),
            boundary,
            boundary.next_up(),
            0.17,
        ] {
            for x in [x, -x] {
                let m = x.abs().sin();
                assert_eq!(
                    signed_sine(x, 1.).to_bits(),
                    (if x > 0. { m } else { -m }).to_bits()
                );
            }
        }
    }

    // Compare every grouped tap with independent one-step reads. Write
    // different excess on each channel between the one-step evaluations.
    #[test]
    fn consecutive_phase_windows_match_sequential_history_across_wrap() {
        let settings = Settings {
            gain: 1.,
            softness: 0.23,
            mode: (1, 1, 0.),
            enhance: 1.,
            adjust: 0.009,
            calibration: 0.007,
            subs: 0.82,
        };
        for rate in [
            44100., 47952.048, 48000., 69999.5123, 88200., 96000., 192000.,
        ] {
            let mut clock = Clock::<PHASES>::default();
            clock.prepare(rate);
            let steps = clock.steps();
            let taps = Taps::new(rate, steps);
            let length = taps.bass[1][0] + 1;
            assert!(length <= HISTORY && steps <= clock.phases());
            assert!(taps.treble[0] + 1 >= steps);
            let mut history = Excess::new(length);
            for t in (0..2 * length + steps).step_by(steps) {
                let mut low = [[0.13, -0.17]; PHASES];
                let mut high = [[0.; 2]; PHASES];
                taps.read::<PHASES>(&history, &mut low, &mut high, &settings, 0);
                for i in 0..steps {
                    let mut a = [[0.13, -0.17]; PHASES];
                    let mut b = [[0.; 2]; PHASES];
                    taps.read::<1>(&history, &mut a, &mut b, &settings, 0);
                    assert_eq!(low[i].map(f64::to_bits), a[0].map(f64::to_bits));
                    assert_eq!(high[i].map(f64::to_bits), b[0].map(f64::to_bits));
                    let n = t + i;
                    history.push([(n % 13) as f32 * 0.25, (n % 31) as f32 * 0.125]);
                }
            }
        }
    }

    #[test]
    fn unclipped_start_preserves_the_first_overload_and_mode_switch() {
        for rate in [44100., 48000., 96000., 192000.] {
            let mut normal = State::default();
            let mut full = State::default();
            for i in 0..96 {
                let controls = [0.75, 0.47, 0.87, ((i / 19) % 3) as f32 * 0.5];
                let a: [f64; 31] = std::array::from_fn(|j| {
                    let t = i * 31 + j;
                    if t < 911 {
                        0.07 * (t as f64 * 0.37).sin()
                    } else {
                        0.65 * (t as f64 * 0.51).cos()
                    }
                });
                let b = a.map(|x| -0.62 * x);
                let render = |s: &mut State| {
                    let (mut l, mut r) = (a, b);
                    s.render(Precision::Double, rate, &controls, &mut l, &mut r);
                    (l.map(f64::to_bits), r.map(f64::to_bits))
                };
                assert_eq!(render(&mut normal), render(&mut full));
                // The first call configured both clocks.
                full.pristine = false;
            }
        }
    }
}
