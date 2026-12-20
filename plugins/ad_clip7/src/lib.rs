//! ADClip7 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{
        self,
        clock::{Clock, STEPS},
    },
    delay::History,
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
const HISTORY: usize = (1352 * (PHASES + 1)).next_power_of_two();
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
struct Channel {
    previous: f64,
    ceiling: f64,
    low: f64,
    filters: [f64; 2],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            previous: 0.0,
            ceiling: 0.99,
            low: 0.0,
            filters: [0.0; 2],
        }
    }
}
fn signed_sine(x: f64, gain: f64) -> f64 {
    let magnitude = (x.abs() * gain).sin();
    if x > 0.0 { magnitude } else { -magnitude }
}
impl Channel {
    fn treble(&self, s: &Settings, taps: &[Frame; 6], channel: usize) -> f64 {
        let mut high = 0.0;
        for (offset, sign) in [1.84_f64 * 2.7, 1.84 * 1.9, 1.84]
            .into_iter()
            .zip([-1.0, 1.0, -1.0])
        {
            let index = offset as usize;
            let fraction = offset.fract();
            let [a, b, c] = std::array::from_fn(|i| taps[index - 1 + i][channel]);
            high += sign * f64::from(a) * (1.0 - fraction);
            high += sign * f64::from(b);
            high += sign * f64::from(c) * fraction;
            high -= sign * f64::from((a - b - (b - c)) / 50.0);
            high *= s.adjust;
        }
        signed_sine(high, 1.0 - s.softness)
    }
    fn bass(&mut self, s: &Settings) {
        if s.enhance == 0. {
            // The input weights are zero. Only the second filter reaches
            // Clips and feeds the next frame when Enhance reopens.
            self.filters = self.filters.map(math::release);
            self.low = signed_sine(self.filters[1], 1.) * 2.;
            return;
        }
        self.low = signed_sine(self.low, s.softness);
        for filter in &mut self.filters {
            *filter = math::one_pole(*filter, self.low, s.calibration);
            self.low = signed_sine(*filter, 1.0);
        }
        self.low *= 2.0;
    }
    fn limit(&mut self, x: f64, softness: f64) -> f64 {
        if x.abs() > self.ceiling && self.ceiling > 0.9 {
            self.ceiling -= 0.01;
        }
        if self.ceiling < 0.99 {
            self.ceiling += 1e-5;
        }
        self.previous = clip::soften_pair(self.previous, x, self.ceiling, softness, || {}).1;
        self.previous
    }
    fn process(
        &mut self,
        input: f64,
        s: &Settings,
        taps: Option<&[Frame; 6]>,
        channel: usize,
    ) -> [f64; 2] {
        let mut x = input * s.gain;
        let excess = (x.abs() - self.ceiling).max(0.0);
        let high = if s.enhance > 0. {
            taps.map_or(-0., |frames| self.treble(s, frames, channel))
        } else {
            0.
        };
        if self.low == 0. && self.filters == [0.; 2] {
            self.low = -0.;
        } else {
            self.bass(s);
        }
        if s.enhance > 0. {
            x += high * (1.0 - (x * (1.0 - s.softness)).abs());
            // The bass filter can still hold a large signal when
            // Enhance reaches zero. Join its limiter feed to bypass,
            // retaining the decay in the separate Clips output.
            x += self.low * s.enhance * (1.0 - (x * s.softness).abs());
        }
        let limited = self.limit(x, s.softness);
        let route = |mode| match mode {
            2 => limited / s.gain,
            3 => excess + high + self.low,
            _ => limited,
        };
        let clipped = |m| route(m).clamp(-self.ceiling, self.ceiling);
        let (a, b, mix) = s.mode;
        let output = if a == b {
            clipped(a)
        } else {
            clipped(a) * (1. - mix) + clipped(b) * mix
        };
        [output, excess]
    }
}
type Frame = [f32; 2];
type Excess = History<Frame, HISTORY>;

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
    fn read(
        &self,
        history: &Excess,
        channels: &mut [Channel; 2],
        s: &Settings,
        quiet: usize,
    ) -> Option<[Frame; 6]> {
        if s.enhance == 0. {
            return None;
        }
        // Add both sides while the tap is in cache. Retain the original
        // order of operations in each feedback loop.
        let mut low = channels.each_ref().map(|c| c.low);
        // quiet counts consecutive zero excess frames, including the
        // newest frame. The taps in each bass bank run oldest first.
        for (bank, sign) in self.bass.iter().zip([-1., 1.]) {
            low = low.map(|x| x * s.subs);
            if quiet <= bank[0] {
                for &age in bank {
                    let [l, r] = history.at(age);
                    low[0] += sign * f64::from(l);
                    low[1] += sign * f64::from(r);
                }
            }
            low = low.map(|x| x * s.subs);
        }
        [channels[0].low, channels[1].low] = low;
        (quiet <= self.treble[5]).then(|| self.treble.map(|age| history.at(age)))
    }
}

struct State {
    history: Excess,
    quiet: usize,
    taps: Taps,
    phase: usize,
    clock: Clock<PHASES>,
    channels: [[Channel; 2]; PHASES],
    fade: Crossfade<usize>,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            history: Default::default(),
            quiet: HISTORY,
            taps: Taps::default(),
            phase: 0,
            clock: Default::default(),
            channels: std::array::from_fn(|_| Default::default()),
            fade: Default::default(),
            noise: Default::default(),
        }
    }
}
impl Kernel<4> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.quiet = HISTORY;
        self.channels = std::array::from_fn(|_| Default::default());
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
            self.taps = Taps::new(sample_rate, self.clock.steps());
            self.channels = std::array::from_fn(|_| Default::default());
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
        let mut frames = [[0.; 2]; STEPS];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            settings.mode = self.fade.advance(mode, sample_rate);
            let mut out = [0.; 2];
            for input in self.clock.samples(dry, &mut frames) {
                let taps = self.taps.read(
                    &self.history,
                    &mut self.channels[self.phase],
                    &settings,
                    self.quiet,
                );
                let [a, b] = &mut self.channels[self.phase];
                let [l, over_l] = a.process(input[0], &settings, taps.as_ref(), 0);
                let [r, over_r] = b.process(input[1], &settings, taps.as_ref(), 1);
                out = [l, r];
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
