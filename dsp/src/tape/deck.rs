//! ToTape's stereo and mono transports share the same bias and head response.
//! Only stereo couples the two speed changes. Mono advances its own dither
//! sequence once per frame, including in double-precision sessions.

use super::{Bias, BiasHistory, Flutter, HeadBump, Motion, Transport};
use crate::{
    Kernel, MonoKernel, Precision,
    delay::History,
    math, noise,
    stages::{DampedIdle, SilentFrames},
};

// The hold outlasts the transport's maximum delay. An input gain of
// zero also stops new audio, even when the source is still live.
#[inline]
fn quiet_frames(clock: &mut SilentFrames, drive: f32, input: &[f64]) -> usize {
    if drive == 0.0 {
        clock.count_silence(input.len())
    } else {
        clock.count_block(input)
    }
}

#[derive(Debug)]
pub struct Recording {
    flutter: Flutter,
    bias: Bias,
    /// Also sets the low-frequency split before the head in ToTape7 and 8.
    pub bump: f32,
    frequency: f32,
}

impl Recording {
    // All six decks have the same five consecutive controls.
    #[inline]
    fn new([depth, speed, bias, bump, frequency]: [f32; 5], scale: f64) -> Self {
        Self {
            flutter: Flutter::new(depth, speed, scale),
            bias: Bias::new(bias, scale),
            bump,
            frequency,
        }
    }
}

#[derive(Debug, Default)]
pub struct StereoDeck {
    // Even a direct call at 192 kHz uses at most taps 435 and 436.
    transport: [Transport<512>; 2],
    bias: [BiasHistory; 2],
    bias_idle: DampedIdle,
    silence: [SilentFrames; 2],
    pub head: HeadBump,
    pub noise: noise::Stereo,
}

impl StereoDeck {
    pub fn reset(&mut self) {
        for head in &mut self.transport {
            head.reset();
        }
        self.bias = Default::default();
        self.bias_idle = Default::default();
        self.silence = Default::default();
        self.head = Default::default();
        self.noise = Default::default();
    }

    /// Prepare flutter, bias and head response for this block.
    /// The stereo control squares the normalized value in single precision.
    #[inline]
    pub fn prepare(
        &mut self,
        controls: [f32; 5],
        drive: f32,
        rate: f64,
        input: [&[f64]; 2],
    ) -> Recording {
        let scale = math::scale(rate);
        let recording = Recording::new(controls, scale);
        let frames = input[0].len();
        let quiet = std::array::from_fn(|ch| quiet_frames(&mut self.silence[ch], drive, input[ch]));
        let resume = self
            .bias_idle
            .advance(recording.bias.enabled, frames, quiet);
        for (ch, history) in self.bias.iter_mut().enumerate() {
            if let Some(gain) = resume.gain(ch) {
                history.decay(gain);
            }
        }
        let hz = f64::from(recording.frequency * recording.frequency) * 175.0 + 25.0;
        self.head
            .tune(recording.bump, hz / rate, scale, frames, quiet);
        recording
    }

    #[inline]
    pub fn record(&mut self, input: [f64; 2], settings: &Recording) -> [f64; 2] {
        let frame = settings
            .flutter
            .stereo(&mut self.transport, input, &mut self.noise);
        std::array::from_fn(|i| settings.bias.process(frame[i], &mut self.bias[i]))
    }
}

/// A mono AU has one track, its stereo adapter two. Both tracks start
/// on the same seed and take one draw per tick, independent of the signal
/// and even in double precision. Only the controls and the clock are shared.
#[derive(Debug)]
pub struct MonoDeck<const C: usize = 1> {
    motion: Motion,
    delays: [History<f64, 512>; C],
    bias: [BiasHistory; C],
    bias_idle: DampedIdle,
    silence: [SilentFrames; C],
    head: HeadBump,
    pub seed: u32,
}

impl<const C: usize> Default for MonoDeck<C> {
    fn default() -> Self {
        const { assert!(C == 1 || C == 2) }
        Self {
            motion: Motion::default(),
            delays: std::array::from_fn(|_| History::default()),
            bias: std::array::from_fn(|_| BiasHistory::default()),
            bias_idle: Default::default(),
            silence: std::array::from_fn(|_| SilentFrames::default()),
            head: Default::default(),
            seed: noise::Stereo::default().left,
        }
    }
}

impl<const C: usize> MonoDeck<C> {
    pub fn reset(&mut self) {
        self.motion = Motion::default();
        for delay in &mut self.delays {
            delay.reset();
        }
        self.bias = std::array::from_fn(|_| BiasHistory::default());
        self.bias_idle = Default::default();
        self.silence = std::array::from_fn(|_| SilentFrames::default());
        self.head = Default::default();
        self.seed = noise::Stereo::default().left;
    }

    /// The mono AU uses a linear frequency control rounded to f32 in hertz.
    #[inline]
    pub fn prepare(
        &mut self,
        controls: [f32; 5],
        drive: f32,
        rate: f64,
        input: [&[f64]; C],
    ) -> Recording {
        let scale = math::scale(rate);
        let recording = Recording::new(controls, scale);
        let frames = input[0].len();
        let mut quiet = [0; 2];
        for ch in 0..C {
            quiet[ch] = quiet_frames(&mut self.silence[ch], drive, input[ch]);
        }
        let resume = self
            .bias_idle
            .advance(recording.bias.enabled, frames, quiet);
        for (ch, history) in self.bias.iter_mut().enumerate() {
            if let Some(gain) = resume.gain(ch) {
                history.decay(gain);
            }
        }
        let hz = (25.0 + f64::from(recording.frequency) * 175.0) as f32;
        self.head
            .tune(recording.bump, f64::from(hz) / rate, scale, frames, quiet);
        recording
    }

    #[inline]
    pub fn input(&self, sample: f64) -> f64 {
        noise::high_gain_denormal(sample, self.seed)
    }

    #[inline]
    pub fn record(&mut self, input: [f64; C], settings: &Recording) -> [f64; C] {
        let frame = settings
            .flutter
            .tracks(&mut self.motion, &mut self.delays, input, self.seed);
        std::array::from_fn(|i| settings.bias.process(frame[i], &mut self.bias[i]))
    }

    #[inline]
    pub fn bump(&mut self, ch: usize, sample: f64) -> f64 {
        if ch == 0 {
            self.head.left(sample)
        } else {
            self.head.right(sample)
        }
    }

    #[inline]
    pub fn output(&mut self, mut frame: [f64; C]) -> [f64; C] {
        noise::xorshift(&mut self.seed);
        for sample in &mut frame {
            noise::dither(sample, self.seed, 5.5e-36);
        }
        frame
    }
}

/// ToTape7–9 have different emphasis, saturation and clipping stages.
/// Each track keeps its own stages and uses the deck's common controls.
pub trait MonoTrack<const N: usize>: Default + Send {
    fn render<const C: usize>(
        deck: &mut MonoDeck<C>,
        channels: &mut [Self; C],
        rate: f64,
        params: &[f32; N],
        audio: [&mut [f64]; C],
    );
}

/// Adapt one mono recording path to a single AU track or two host channels.
#[derive(Debug)]
pub struct Tracks<T, const C: usize = 1> {
    deck: MonoDeck<C>,
    channels: [T; C],
}
impl<T: Default, const C: usize> Default for Tracks<T, C> {
    fn default() -> Self {
        Self {
            deck: MonoDeck::default(),
            channels: std::array::from_fn(|_| T::default()),
        }
    }
}
impl<T: Default, const C: usize> Tracks<T, C> {
    fn clear(&mut self) {
        self.deck.reset();
        self.channels = std::array::from_fn(|_| T::default());
    }
}
impl<T: MonoTrack<N>, const N: usize> MonoKernel<N> for Tracks<T> {
    fn reset(&mut self) {
        self.clear();
    }
    fn render_mono(&mut self, _: Precision, rate: f64, params: &[f32; N], samples: &mut [f64]) {
        T::render(&mut self.deck, &mut self.channels, rate, params, [samples]);
    }
}
impl<T: MonoTrack<N>, const N: usize> Kernel<N> for Tracks<T, 2> {
    fn reset(&mut self) {
        self.clear();
    }
    fn render(
        &mut self,
        _: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        T::render(
            &mut self.deck,
            &mut self.channels,
            rate,
            params,
            [left, right],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bias_and_head_share_the_hold_but_release_only_the_quiet_input() {
        fn resume(gaps: &[usize]) -> StereoDeck {
            let mut deck = StereoDeck::default();
            let on = [0., 0.5, 0., 1., 0.];
            let off = [0., 0.5, 0.5, 0., 0.];
            let signal = [0.125; 2048];
            let zeros = [0.; 2048];
            let recording = deck.prepare(on, 0.5, 44_100., [&signal, &signal]);
            for &x in &signal {
                let [l, r] = deck.record([x; 2], &recording);
                deck.head.left(l);
                deck.head.right(r);
            }
            for &frames in gaps {
                deck.prepare(off, 0.5, 44_100., [&zeros[..frames], &signal[..frames]]);
                let recording = deck.prepare(on, 0.5, 44_100., [&[0.], &[0.125]]);
                let [l, r] = deck.record([0., 0.125], &recording);
                deck.head.left(l);
                deck.head.right(r);
            }
            deck
        }

        let short = resume(&[2047]);
        assert!(short.bias[0].peak > 0.1 && short.head.left > 0.1);
        let expired = resume(&[2048]);
        assert_eq!(expired.bias[0].previous, [0.; 9]);
        assert_eq!(expired.bias[0].peak, 0.);
        assert_eq!(expired.head.left, 0.);

        let mut repeated = resume(&[1024; 16]);
        assert_eq!(repeated.bias[0].previous, [0.; 9]);
        assert_eq!(repeated.bias[0].peak, 0.);
        assert_eq!(repeated.head.left, 0.);
        for _ in 0..1024 {
            assert_eq!(repeated.head.left(0.), 0.);
        }
        assert!(repeated.bias[1].peak > 0.1 && repeated.head.right > 0.1);
    }
}
