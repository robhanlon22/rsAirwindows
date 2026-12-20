//! ToTape's stereo and mono transports share the same bias and head response.
//! Only stereo couples the two speed changes. Mono advances its own dither
//! sequence once per frame, including in double-precision sessions.

use super::{Bias, BiasHistory, Flutter, HeadBump, Transport};
use crate::{
    math, noise,
    stages::{DampedIdle, SilentFrames},
};

// The hold outlasts the transport's maximum delay. An input gain of
// zero also stops new audio, even when the source is still live.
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
    transport: [Transport; 2],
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

    pub fn record(&mut self, input: [f64; 2], settings: &Recording) -> [f64; 2] {
        let frame = settings
            .flutter
            .stereo(&mut self.transport, input, &mut self.noise);
        std::array::from_fn(|i| settings.bias.process(frame[i], &mut self.bias[i]))
    }
}

const MONO_SEED: u32 = 123_456_789;

#[derive(Debug)]
pub struct MonoDeck {
    transport: Transport,
    bias: BiasHistory,
    bias_idle: DampedIdle,
    silence: SilentFrames,
    head: HeadBump,
    pub seed: u32,
}

impl Default for MonoDeck {
    fn default() -> Self {
        Self {
            transport: Default::default(),
            bias: Default::default(),
            bias_idle: Default::default(),
            silence: Default::default(),
            head: Default::default(),
            seed: MONO_SEED,
        }
    }
}

impl MonoDeck {
    pub fn reset(&mut self) {
        self.transport.reset();
        self.bias = Default::default();
        self.bias_idle = Default::default();
        self.silence = Default::default();
        self.head = Default::default();
        self.seed = MONO_SEED;
    }

    /// Prepare flutter, bias and head response for this block.
    /// The mono AU uses a linear frequency control rounded to f32 in hertz.
    pub fn prepare(
        &mut self,
        controls: [f32; 5],
        drive: f32,
        rate: f64,
        input: &[f64],
    ) -> Recording {
        let scale = math::scale(rate);
        let recording = Recording::new(controls, scale);
        let frames = input.len();
        let quiet = [quiet_frames(&mut self.silence, drive, input), 0];
        let resume = self
            .bias_idle
            .advance(recording.bias.enabled, frames, quiet);
        if let Some(gain) = resume.gain(0) {
            self.bias.decay(gain);
        }
        let hz = (25.0 + f64::from(recording.frequency) * 175.0) as f32;
        self.head
            .tune(recording.bump, f64::from(hz) / rate, scale, frames, quiet);
        recording
    }

    pub fn input(&self, sample: f64) -> f64 {
        noise::high_gain_denormal(sample, self.seed)
    }

    pub fn record(&mut self, sample: f64, settings: &Recording) -> f64 {
        let delayed = settings
            .flutter
            .mono(&mut self.transport, sample, self.seed);
        settings.bias.process(delayed, &mut self.bias)
    }

    pub fn bump(&mut self, sample: f64) -> f64 {
        self.head.left(sample)
    }

    pub fn output(&mut self, mut sample: f64) -> f64 {
        noise::xorshift(&mut self.seed);
        noise::dither(&mut sample, self.seed, 5.5e-36);
        sample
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
