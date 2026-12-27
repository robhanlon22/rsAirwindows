//! Three four-band EQ passes surround a compressor and a tape stage.
//! Stereo links the detector across channels. Each mono instance uses
//! its own detector and the original, stronger EQ curve.
use super::strip::{Correction, Transfer, interpolate};
use super::{
    Timing,
    compressor::{self, Detector, Response},
};
use crate::{
    filters::angle::{VariableCut, cutoffs},
    stages::SilentFrames,
};

/// Multiplier of a single X3 EQ pass. Mono uses the steeper original curve.
pub fn band_gain(control: f64, mono: bool) -> f64 {
    let gain = (control + 0.5).powf(3.0);
    if mono {
        (gain + 2.0) * 0.3333333
    } else {
        (gain + 3.0) * 0.25
    }
}

#[derive(Debug, Clone, Copy)]
struct Compression {
    response: Response,
    compress: bool,
    bypass: bool,
}

impl Compression {
    #[inline]
    fn new(rate: f64, scale: f64, [threshold, attack, release, mix]: [f64; 4]) -> Self {
        Self {
            response: Response::new(rate, scale, attack, release),
            compress: mix > 0.499999,
            bypass: threshold > 0.9999,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Levels {
    gain: [f64; 4],
    width: [f64; 3],
    threshold: f64,
    dry: f64,
    tape: f64,
    lowpass: f64,
    highpass: f64,
    output: [f64; 2],
}
impl Levels {
    fn values(&self) -> [f64; 14] {
        let [high, upper, lower, low] = self.gain;
        let [a, b, c] = self.width;
        [
            high,
            upper,
            lower,
            low,
            a,
            b,
            c,
            self.threshold,
            self.dry,
            self.tape,
            self.lowpass,
            self.highpass,
            self.output[0],
            self.output[1],
        ]
    }
    fn from_values(values: [f64; 14]) -> Self {
        let [
            high,
            upper,
            lower,
            low,
            a,
            b,
            c,
            threshold,
            dry,
            tape,
            lowpass,
            highpass,
            left,
            right,
        ] = values;
        Self {
            gain: [high, upper, lower, low],
            width: [a, b, c],
            threshold,
            dry,
            tape,
            lowpass,
            highpass,
            output: [left, right],
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    controls: [f32; 20],
    output: [f64; 2],
    mono: bool,
    smoothing: Timing,
    crossovers: [Timing; 3],
    compression: Compression,
    input: f64,
    mode: f64,
    tape: bool,
}

impl Settings {
    // The slow gain smoother samples a new control frame only at the
    // end of each interpolation cycle. Compute the nonlinear endpoints
    // on that tick. The detector and EQ timing still run every frame.
    fn targets(&self) -> Levels {
        let [
            high,
            upper,
            lower,
            low,
            treble,
            high_mid,
            low_mid,
            bass,
            threshold,
            _,
            _,
            mix,
            _,
            _,
            _,
            tape,
            lowpass,
            _,
            highpass,
            _,
        ] = self.controls.map(f64::from);
        let [a, b, c, d] = [treble - 0.3, high_mid - 0.5, low_mid - 0.7, bass - 0.9];
        let scale = crate::math::scale(self.compression.response.rate);
        let [lowpass, highpass] = cutoffs(lowpass, highpass, scale);
        Levels {
            gain: [high, upper, lower, low].map(|x| band_gain(x, self.mono)),
            width: [b - a, c - b, d - c].map(|width| 0.84 + width * 0.1666666),
            threshold: compressor::threshold(threshold),
            dry: compressor::dry_mix(mix),
            tape: tape * 3.0 + 1.0,
            lowpass,
            highpass,
            output: self.output,
        }
    }
}

#[derive(Debug)]
struct Smoother {
    oldest: [f64; 14],
    previous: [f64; 14],
    target: [f64; 14],
    phase: f64,
    steady: bool,
}

impl Smoother {
    fn new(initial: &Levels) -> Self {
        let target = initial.values();
        Self {
            oldest: target,
            previous: target,
            target,
            phase: 0.0,
            steady: true,
        }
    }

    fn advance(&mut self, settings: &Settings) -> Levels {
        if settings.smoothing.tick(&mut self.phase) {
            self.oldest = self.previous;
            self.previous = self.target;
            self.target = settings.targets().values();
            self.steady = self.oldest == self.previous && self.previous == self.target;
        }
        if self.steady {
            return Levels::from_values(self.target);
        }
        Levels::from_values(std::array::from_fn(|i| {
            let (old, mid, new) = (self.oldest[i], self.previous[i], self.target[i]);
            // A stationary low-pass must stay at exactly 1.0 while other
            // controls move. A reversal can leave the middle point different.
            if old == mid && mid == new {
                new
            } else {
                interpolate(old, mid, new, self.phase)
            }
        }))
    }
}

// All three EQ passes on both sides advance the same three clocks.
// Only the sums and interpolation points depend on the audio path.
#[derive(Debug, Clone, Copy)]
struct Tick {
    phase: f64,
    step: f64,
    sample: bool,
}

impl Tick {
    #[inline]
    fn advance(phase: &mut f64, timing: Timing) -> Self {
        let sample = timing.tick(phase);
        Self {
            phase: *phase,
            step: timing.step,
            sample,
        }
    }
}

// Advance adjacent channels on the same clock. Keep one set of audio
// sums and interpolation points per channel, even for dual mono.
#[derive(Debug)]
struct Crossover<const N: usize> {
    sum: [f64; N],
    points: [[f64; N]; 3],
}

impl<const N: usize> Default for Crossover<N> {
    fn default() -> Self {
        Self {
            sum: [0.; N],
            points: [[0.; N]; 3],
        }
    }
}

impl<const N: usize> Crossover<N> {
    #[inline]
    fn lowpass(&mut self, input: [f64; N], tick: Tick, width: f64) -> [f64; N] {
        for (sum, x) in self.sum.iter_mut().zip(input) {
            *sum += x * tick.step;
        }
        if tick.sample {
            self.points.rotate_left(1);
            self.points[2] = self.sum.map(|sum| sum * (0.5 - tick.step * 0.082));
            self.sum = [0.0; N];
        }
        let t = tick.phase;
        let [old, mid, new] = self.points;
        std::array::from_fn(|i| {
            let mut low = mid[i] + old[i] * (1.0 - t) * (1.0 - t);
            low += mid[i] * 2.0 * (1.0 - t) * t + new[i] * t * t;
            low * width
        })
    }
}

#[derive(Debug, Default)]
struct Equalizer<const N: usize>([Crossover<N>; 3]);

impl<const N: usize> Equalizer<N> {
    #[inline]
    fn process(&mut self, input: [f64; N], timing: &[Tick; 3], levels: &Levels) -> [f64; N] {
        let upper = self.0[0].lowpass(input, timing[0], levels.width[0]);
        let lower = self.0[1].lowpass(upper, timing[1], levels.width[1]);
        let bass = self.0[2].lowpass(lower, timing[2], levels.width[2]);
        let [a, b, c, d] = levels.gain;
        std::array::from_fn(|i| {
            (input[i] - upper[i]) * a
                + (upper[i] - lower[i]) * b
                + (lower[i] - bass[i]) * c
                + bass[i] * d
        })
    }
}

#[derive(Debug, Default)]
struct Channel {
    transfer: Transfer,
    silence: SilentFrames,
}

impl Channel {
    fn decode(&mut self, mut sample: f64, settings: &Settings) -> f64 {
        if settings.mode > 0.5 {
            sample = self.transfer.decode(sample, settings.mode, Correction::Raw);
        }
        sample
    }

    fn drive(&mut self, x: f64, levels: &Levels, amount: f64) -> f64 {
        if amount > 0. {
            let tape = self.transfer.tape(x * levels.tape);
            if amount == 1. {
                tape
            } else {
                x + (tape - x) * amount
            }
        } else {
            // Only the tape differences have expired. The console
            // encoder and decoder still share their own live history.
            self.transfer.reset_tape();
            x
        }
    }

    fn output(&mut self, mut x: f64, settings: &Settings) -> f64 {
        if settings.mode <= 0.5 {
            x = self.transfer.encode(x, settings.mode, Correction::Raw);
        }
        x
    }
}

#[derive(Debug)]
pub struct Strip<const N: usize, const DETECTORS: usize = 1> {
    smoother: Option<Smoother>,
    phases: [f64; 3],
    compressors: [Detector; DETECTORS],
    tape_mix: crate::ramp::Switch,
    channels: [Channel; N],
    eq: [Equalizer<N>; 3],
    highpass: VariableCut<N>,
    lowpass: VariableCut<N>,
}

impl<const N: usize, const DETECTORS: usize> Default for Strip<N, DETECTORS> {
    fn default() -> Self {
        Self {
            smoother: None,
            phases: [0.; 3],
            compressors: std::array::from_fn(|_| Detector::default()),
            tape_mix: Default::default(),
            channels: std::array::from_fn(|_| Channel::default()),
            eq: Default::default(),
            highpass: Default::default(),
            lowpass: Default::default(),
        }
    }
}

impl<const N: usize, const DETECTORS: usize> Strip<N, DETECTORS> {
    pub fn reset(&mut self) {
        self.smoother = None;
        self.phases = [0.; 3];
        self.compressors = std::array::from_fn(|_| Detector::default());
        self.tape_mix = Default::default();
        self.eq = Default::default();
        for channel in &mut self.channels {
            channel.transfer = Transfer::default();
            channel.silence = Default::default();
        }
        self.highpass.reset();
        self.lowpass.reset();
    }

    /// Pole count is constant for this block, while the cutoffs follow
    /// the smoothing clock. Count quiet input before adding the noise guard.
    #[inline]
    pub fn prepare(
        &mut self,
        rate: f64,
        controls: &[f32; 20],
        output: [f64; 2],
        audio: [&[f64]; N],
    ) -> Settings {
        let (settings, [low_poles, high_poles]) = Self::map_controls(rate, controls, output);
        let frames = audio.first().map_or(0, |samples| samples.len());
        let quiet = std::array::from_fn(|i| self.channels[i].silence.count_block(audio[i]));
        self.lowpass.prepare(low_poles, frames, quiet);
        self.highpass.prepare(high_poles, frames, quiet);
        settings
    }

    #[inline]
    fn map_controls(rate: f64, controls: &[f32; 20], output: [f64; 2]) -> (Settings, [f64; 2]) {
        let [_, _, _, _, treble, high_mid, low_mid, bass, rest @ ..] = controls.map(f64::from);
        let [
            threshold,
            attack,
            release,
            mix,
            input,
            mode,
            smooth,
            tape,
            filters @ ..,
        ] = rest;
        let [_, low_q, _, high_q] = filters;
        let scale = crate::math::scale(rate);
        let [a, b, c, d] = [treble - 0.3, high_mid - 0.5, low_mid - 0.7, bass - 0.9];
        let top = 0.75 + a * 0.25;
        let bottom = 0.25 + d * 0.25;
        let middle = (top + bottom + b + c) * 0.25;
        let poles = |q: f64| (q * 3.0).powf(3.0) + 1.0;
        let low_poles = poles(low_q);
        let high_poles = if high_q == low_q {
            low_poles
        } else {
            poles(high_q)
        };
        let settings = Settings {
            controls: *controls,
            output,
            mono: N == DETECTORS,
            smoothing: Timing::smoothing(scale, smooth),
            crossovers: [top, middle, bottom].map(|x| Timing::new(x / scale)),
            compression: Compression::new(rate, scale, [threshold, attack, release, mix]),
            input: input * 2.0,
            mode,
            tape: tape >= 0.0001,
        };
        (settings, [low_poles, high_poles])
    }

    #[inline]
    fn front(&mut self, frame: [f64; N], settings: &Settings) -> ([f64; N], f64, f64, [f64; 2]) {
        let smoother = self
            .smoother
            .get_or_insert_with(|| Smoother::new(&settings.targets()));
        let levels = smoother.advance(settings);
        let ticks =
            std::array::from_fn(|i| Tick::advance(&mut self.phases[i], settings.crossovers[i]));
        let decoded: [_; N] = std::array::from_fn(|i| self.channels[i].decode(frame[i], settings));
        #[cfg(feature = "meters")]
        super::meter::input(decoded);
        let frame = decoded.map(|x| x * settings.input);
        let input = self.eq[0].process(frame, &ticks, &levels);
        let comp = &settings.compression;
        const { assert!(DETECTORS == 1 || DETECTORS == N) }
        // ConsoleX3Mono has identical controls on both sides, but the
        // detector listens only to the channel whose gain it adjusts.
        let processed: [f64; N] = if DETECTORS == 1 {
            self.compressors[0].process_frame_peak(
                input,
                &comp.response,
                levels.threshold,
                levels.dry,
                comp.compress,
                comp.bypass,
            )
        } else {
            std::array::from_fn(|i| {
                self.compressors[i].process_frame_peak(
                    [input[i]],
                    &comp.response,
                    levels.threshold,
                    levels.dry,
                    comp.compress,
                    comp.bypass,
                )[0]
            })
        };
        // Smooth the participation separately from drive. The tri-point
        // gain smoother can be several hundred frames between ticks.
        let tape = self.tape_mix.advance(settings.tape, comp.response.rate);
        let feed = self.eq[1].process(processed, &ticks, &levels);
        #[cfg(feature = "meters")]
        if tape > 0. {
            super::meter::tape(feed, levels.tape * tape);
        }
        let driven = std::array::from_fn(|i| self.channels[i].drive(feed[i], &levels, tape));
        let driven = self.eq[2].process(driven, &ticks, &levels);
        (driven, levels.highpass, levels.lowpass, levels.output)
    }

    #[inline]
    pub fn process(&mut self, frame: [f64; N], settings: &Settings) -> [f64; N] {
        self.group([frame], settings)[0]
    }

    /// The mode is fixed within a run. Only one of the input decoder
    /// and output encoder can touch the console history in that run.
    pub fn group<const B: usize>(
        &mut self,
        frames: [[f64; N]; B],
        settings: &Settings,
    ) -> [[f64; N]; B] {
        const { assert!(B == 1 || B == 2) }
        let points = frames.map(|frame| self.front(frame, settings));
        let rate = settings.compression.response.rate;
        let high = self
            .highpass
            .group::<true, B>(points.map(|p| p.0), points.map(|p| p.1), rate);
        let low = self
            .lowpass
            .group::<false, B>(high, points.map(|p| p.2), rate);
        std::array::from_fn(|i| {
            #[cfg(feature = "meters")]
            super::meter::fader(low[i]);
            let frame: [_; N] =
                super::meter::sample(std::array::from_fn(|ch| low[i][ch] * points[i].3[ch]));
            std::array::from_fn(|ch| self.channels[ch].output(frame[ch], settings))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_selection_uses_the_supplied_clock() {
        // A departure a fraction of a tick early changes the stored
        // position next time a deeper high-pass stage opens.
        let mut strip = Strip::<2>::default();
        for rate in [44100., 48000., 96000., 192000.] {
            let settings = strip.prepare(rate, &[0.5; 20], [0.5; 2], [&[], &[]]);
            assert_eq!(settings.compression.response.rate, rate);
        }
    }

    #[test]
    fn a_reversal_keeps_the_middle_control_point() {
        let mut controls = [0.5; 20];
        controls[16] = 1.0;
        let mut settings = Strip::<2>::default().prepare(44_100., &controls, [0.5; 2], [&[], &[]]);
        settings.smoothing = Timing {
            step: 0.5,
            end: 0.75,
        };
        let mut smoother = Smoother::new(&settings.targets());
        settings.output[0] = 1.;
        smoother.advance(&settings);
        assert_eq!(smoother.advance(&settings).output[0], 0.5);
        settings.output[0] = 0.5;
        smoother.advance(&settings);
        assert_eq!(smoother.advance(&settings).output[0], 0.75);
        let levels = smoother.advance(&settings);
        assert_eq!(levels.output, [0.875, 0.5]);
        assert_eq!(levels.lowpass, 1.);
    }
}
