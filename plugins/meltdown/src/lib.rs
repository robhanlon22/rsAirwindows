//! Meltdown · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,1,1>, metadata::METADATA);

use metadata::{HZ, WINDOW, latency};
const CAPACITY: usize = (WINDOW as usize * 192_000).div_ceil(44_100);

#[derive(Clone, Copy, Default)]
struct Frame {
    samples: [f64; 2],
    wet: f64,
}

struct State {
    history: Box<[Frame]>,
    stream: Stream,
}

impl Default for State {
    fn default() -> Self {
        Self {
            history: vec![Frame::default(); CAPACITY].into_boxed_slice(),
            stream: Stream::default(),
        }
    }
}

#[derive(Default)]
struct Stream {
    period: f64,
    head: usize,
    ready: bool,
    remainder: f64,
    writing: Window,
    queued: Window,
    playing: Window,
    noise: noise::Stereo,
}

#[derive(Default)]
struct Window {
    width: usize,
    frame: usize,
    channels: [Peak; 2],
}

struct Peak {
    maximum: f64,
    position: usize,
    tail: f64,
    start: f64,
    target: f64,
}

impl Default for Peak {
    fn default() -> Self {
        Self {
            maximum: 0.,
            position: 0,
            tail: 0.,
            start: 1.,
            target: 1.,
        }
    }
}

fn inverse(x: f64) -> f64 {
    if x > 0.0 { 1.0 / x } else { x }
}

impl Peak {
    fn observe(&mut self, level: f64, frame: usize, in_tail: bool) {
        if level < noise::DENORMAL_THRESHOLD {
            return;
        }
        if in_tail {
            self.tail = self.tail.max(level);
        }
        if level > self.maximum {
            self.maximum = level;
            self.position = frame;
        }
    }
    fn apply(&mut self, sample: f64, seed: u32, frame: usize, wet: f64) -> f64 {
        // Mix travels with the audio. A later edit must never change the
        // gain applied to a sample that entered the lookahead before it.
        self.target = inverse(self.maximum.max(1.0 - wet));
        if sample.abs() < noise::DENORMAL_THRESHOLD {
            return noise::denormal(sample, seed) * (1.0 - wet);
        }
        let gain = if frame < self.position {
            self.start + (self.target - self.start) * (frame as f64 / self.position as f64)
        } else {
            self.target
        };
        (sample * gain).clamp(-1.0, 1.0) * wet + sample * (1.0 - wet)
    }
}

impl Stream {
    fn collect(&mut self, samples: [f64; 2]) {
        let w = &mut self.writing;
        if w.frame == 0 {
            // Carry the fractional boundary across windows. Audio delay is
            // always ceil(period / HZ), even for the shorter windows.
            let span = self.period - self.remainder;
            w.width = (span / HZ).ceil() as usize;
            self.remainder = w.width as f64 * HZ - span;
        }
        w.frame += 1;
        let tail = (0.16180339887498948 * w.width as f64) as usize;
        for (ch, x) in w.channels.iter_mut().zip(samples) {
            ch.observe(x.abs(), w.frame, w.frame > w.width - tail);
        }
        if w.frame == w.width {
            // A completed window waits at most one frame for playback.
            debug_assert_eq!(self.queued.width, 0);
            w.frame = 0;
            self.queued = std::mem::take(w);
        }
    }
    fn emit(&mut self, frame: Frame, precision: Precision) -> [f64; 2] {
        if self.playing.frame == self.playing.width {
            debug_assert_ne!(self.queued.width, 0);
            for (ch, prev) in self.queued.channels.iter_mut().zip(&self.playing.channels) {
                ch.start = inverse(inverse(prev.target).max(ch.tail));
            }
            self.playing = std::mem::take(&mut self.queued);
        }
        let w = &mut self.playing;
        w.frame += 1;
        let out = [
            w.channels[0].apply(frame.samples[0], self.noise.left, w.frame, frame.wet),
            w.channels[1].apply(frame.samples[1], self.noise.right, w.frame, frame.wet),
        ];
        self.noise.output_decorrelated(out, precision)
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        // Read the delay only once every slot has been overwritten.
        self.stream = Stream::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let wet = 1.0 - (1.0 - f64::from(params[0])).powf(3.0);
        let period = f64::from(WINDOW) * rate;
        let delay = latency(rate) as usize;
        let s = &mut self.stream;
        if period != s.period {
            *s = Stream {
                period,
                ..Stream::default()
            };
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = Frame {
                samples: [*l, *r],
                wet,
            };
            [*l, *r] = if s.ready {
                s.emit(self.history[s.head], precision)
            } else {
                [0.; 2]
            };
            s.collect(input.samples);
            self.history[s.head] = input;
            s.head += 1;
            if s.head == delay {
                s.head = 0;
                s.ready = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, State};
    const N: usize = super::WINDOW as usize;
    fn window(prefix: [f64; 5]) -> [f64; 2 * N] {
        let mut audio = [0.0; 2 * N];
        audio[..5].copy_from_slice(&prefix);
        audio
    }
    #[test]
    fn lookahead_interpolates_before_each_channels_peak() {
        let mut left = window([0.25, 0.25, 0.25, 2.0, 0.25]);
        let mut right = window([0.25, 2.0, 0.25, 0.25, 0.25]);
        State::default().render(
            airwindows_dsp::Precision::Double,
            44100.0,
            &[1.0],
            &mut left,
            &mut right,
        );
        assert_eq!(left[N..N + 5], [0.21875, 0.1875, 0.15625, 1.0, 0.125]);
        assert_eq!(right[N..N + 5], [0.1875, 1.0, 0.125, 0.125, 0.125]);
    }

    #[test]
    fn silence_stays_quiet_before_and_after_a_tiny_peak() {
        for single in [false, true] {
            let mut processor = (super::DESCRIPTOR.create)();
            for peak in [1e-12, 0.5] {
                let mut left = window([0.0, 0.0, 0.0, 0.0, peak]);
                let mut right = window([-peak, 0.0, 0.0, 0.0, 0.0]);
                if single {
                    processor.process_f32(44100.0, &[1.0], &mut left, &mut right);
                } else {
                    processor.process(44100.0, &[1.0], &mut left, &mut right);
                }
                let (left, right) = (&left[N..], &right[N..]);
                assert!(left[..4].iter().chain(&right[1..]).all(|x| x.abs() < 1e-7));
                assert!((left[4] - 1.0).abs() < 1e-6);
                assert!((right[0] + 1.0).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn a_subthreshold_tail_is_silence_even_at_full_wet() {
        for precision in [
            airwindows_dsp::Precision::Single,
            airwindows_dsp::Precision::Double,
        ] {
            let mut processor = State::default();
            let mut silent = State::default();
            for level in [1e-25, 1e-25, 1e-310, 1e-310] {
                let mut left = [level; N];
                let mut right = [-level; N];
                left[N - 1] *= 2.0;
                right[N - 1] *= 2.0;
                let mut zero_l = [0.0; N];
                let mut zero_r = [0.0; N];
                silent.render(precision, 44100.0, &[1.0], &mut zero_l, &mut zero_r);
                processor.render(precision, 44100.0, &[1.0], &mut left, &mut right);
                assert_eq!(left, zero_l);
                assert_eq!(right, zero_r);
            }
        }
    }

    #[test]
    fn lookahead_tracks_seconds_across_splits_and_wet_edits() {
        for rate in [44100., 47999.75, 48000., 88200., 96000., 176400., 192000.] {
            let d = super::latency(rate) as usize;
            let n = 41 * d + 7;
            let signal = (0..n)
                .map(|j| (j as f64 * 0.183).sin() * 0.25 + 0.26)
                .collect::<Vec<_>>();
            let render = |chunk: usize, edit: usize| {
                let mut processor = (super::DESCRIPTOR.create)();
                let (mut left, mut right) = (signal.clone(), signal.clone());
                for (l, r, wet) in {
                    let (a, b) = left.split_at_mut(edit);
                    let (c, e) = right.split_at_mut(edit);
                    [(a, c, 0.), (b, e, 1.)]
                } {
                    for (x, y) in l.chunks_mut(chunk).zip(r.chunks_mut(chunk)) {
                        processor.process(rate, &[wet], x, y);
                    }
                }
                assert_eq!(left, right);
                left
            };
            let edit = 2 * d + 61;
            let out = render(n, edit);
            assert_eq!(out, render(53, edit));
            assert_eq!(out, render(1, edit));
            assert!(out[..d].iter().all(|x| *x == 0.));
            assert_eq!(&out[d..d + edit], &signal[..edit]);
            assert!(out[d + edit..].contains(&1.0));
            // Window boundaries may only round up once, even after many
            // passes through the fractional phase.
            let mut state = super::Stream {
                period: rate * N as f64,
                ..Default::default()
            };
            let mut elapsed = 0;
            for i in 1..=500 {
                loop {
                    state.collect([0.25, -0.25]);
                    elapsed += 1;
                    if state.queued.width != 0 {
                        break;
                    }
                }
                state.queued = Default::default();
                assert_eq!(
                    elapsed,
                    (f64::from(i) * state.period / super::HZ).ceil() as usize
                );
            }
        }
    }

    #[test]
    fn changing_rate_or_resetting_discards_the_entire_lookahead() {
        let mut processor = (super::DESCRIPTOR.create)();
        for rate in [192000., 44100., 44100.] {
            let d = super::latency(rate) as usize;
            let mut left = vec![1.; 2 * d - 1];
            let mut right = left.clone();
            processor.process(rate, &[0.], &mut left, &mut right);
            assert!(left[..d].iter().all(|x| *x == 0.));
            assert_eq!(left[d], 1.);
            if rate == 44100. {
                processor.reset();
            }
        }
    }
}
