//! Melt · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, delay::History, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

// At the maximum Range the last active tap is floor(113 * 141.5) = 15989.
// The power-of-two ring leaves room for that delay and the current sample.
const HISTORY: usize = 16_384;
const RATIOS: [f64; 30] = [
    2.0, 3.0, 5.0, 7.0, 11.0, 13.0, 17.0, 19.0, 23.0, 29.0, 31.0, 37.0, 41.0, 43.0, 47.0, 53.0,
    59.0, 61.0, 67.0, 71.0, 73.0, 79.0, 83.0, 89.0, 97.0, 101.0, 103.0, 107.0, 109.0, 113.0,
];

#[derive(Debug, Default)]
struct State {
    motion: Motion,
    channels: [Channel; 2],
    noise: noise::Stereo,
}

struct Sweep {
    minimum: f64,
    maximum: f64,
    interval: usize,
}

impl Sweep {
    fn new(depth: f32, range: f32) -> Self {
        let depth = f64::from(depth);
        let maximum = f64::from(range) * 139.5 + 2.0;
        Self {
            minimum: maximum * (1.0 - depth),
            maximum,
            // The original advances when the integer clock strictly exceeds
            // the control-derived period. It counts samples at the host rate.
            interval: (1.0 / (depth.powf(2.0) + 0.001)) as usize + 1,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Tap {
    delay: usize,
    growing: bool,
}

impl Default for Tap {
    fn default() -> Self {
        Self {
            delay: 1,
            growing: true,
        }
    }
}

impl Tap {
    fn advance(&mut self, minimum: usize, maximum: usize) {
        // A tap spends a second tick at each limit before reversing. If
        // Range changes, only the tap whose turn has arrived moves.
        if self.growing {
            if self.delay >= maximum {
                self.delay = maximum;
                self.growing = false;
            } else {
                self.delay = (self.delay + 1).max(minimum);
            }
        } else if self.delay <= minimum {
            self.delay = minimum;
            self.growing = true;
        } else {
            self.delay = (self.delay - 1).min(maximum);
        }
    }
}

#[derive(Debug, Default)]
struct Motion {
    taps: [Tap; RATIOS.len()],
    current: usize,
    elapsed: usize,
}

impl Motion {
    fn advance(&mut self, sweep: &Sweep) {
        if self.elapsed >= sweep.interval {
            self.elapsed = 0;
            self.current = (self.current + 1) % self.taps.len();
            let ratio = RATIOS[self.current];
            self.taps[self.current].advance(
                (ratio * sweep.minimum) as usize,
                (ratio * sweep.maximum) as usize,
            );
        }
        self.elapsed += 1;
    }
}

const INITIAL_SCALE: f32 = 0.999;

#[derive(Debug)]
struct Channel {
    history: History<f32, HISTORY>,
    sum: f32,
    scale: f32,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            history: History::default(),
            sum: 0.,
            scale: INITIAL_SCALE,
        }
    }
}

impl Channel {
    fn reset(&mut self) {
        self.history.reset();
        self.sum = 0.;
        self.scale = INITIAL_SCALE;
    }

    fn process(&mut self, sample: f64, taps: &[Tap; RATIOS.len()]) -> f64 {
        self.history.push(sample as f32);

        // Keep the two original Float32 rounding points. Overload used to
        // drive this damping factor past zero and eventually below -1.
        let decay = (f64::from(self.scale) * 0.9999) as f32;
        let correction = (100.0 - f64::from(self.sum).abs()) * 0.000_001;
        self.scale = (f64::from(decay) + correction).clamp(0.0, 1.0) as f32;

        let mut sum = self.sum;
        for pair in taps.chunks_exact(2).rev() {
            sum *= self.scale;
            sum -= self.history.at(pair[1].delay);
            sum += self.history.at(pair[0].delay);
        }
        // Opposite taps close to f32::MAX can overflow a subtraction even
        // with no feedback. Discard that excursion before the next frame.
        self.sum = if sum.is_finite() { sum } else { 0.0 };
        f64::from(self.sum)
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.motion = Motion::default();
        self.noise = noise::Stereo::default();
        for channel in &mut self.channels {
            channel.reset();
        }
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[depth, range, output, wet] = params;
        let sweep = Sweep::new(depth, range);
        let gain = f64::from(output) * 0.05;
        let wet = f64::from(wet);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            self.motion.advance(&sweep);
            let frame = std::array::from_fn(|i| {
                let signal = self.channels[i].process(input[i], &self.motion.taps) * gain;
                if wet < 1.0 {
                    input[i] * (1.0 - wet) + signal * wet
                } else {
                    signal
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_tap_reaches_an_impulse_across_the_write_wrap() {
        let mut channel = Channel::default();
        let mut taps = [Tap::default(); RATIOS.len()];
        taps[0].delay = 15_988;
        taps[1].delay = 15_989;
        for frame in 0..=15_988_usize {
            let sample = if frame == 0 { 1.0 } else { 0.0 };
            let output = channel.process(sample, &taps);
            assert_eq!(output, if frame == 15_988 { 1.0 } else { 0.0 });
        }
    }

    #[test]
    fn a_tap_repeats_the_endpoint_before_changing_direction() {
        let mut tap = Tap::default();
        for delay in [2, 2, 1, 0, 0, 1] {
            tap.advance(0, 2);
            assert_eq!(tap.delay, delay);
        }
        tap.advance(37, 42);
        assert_eq!(tap.delay, 37);
        tap.advance(0, 1);
        assert_eq!(tap.delay, 1);
        tap.advance(0, 1);
        assert_eq!(tap.delay, 0);
    }

    #[test]
    fn opposite_full_range_taps_do_not_poison_the_next_frame() {
        let mut channel = Channel::default();
        let mut taps = [Tap::default(); RATIOS.len()];
        taps[0].delay = 0;
        channel.history.push(-f32::MAX);
        let extreme = channel.process(f64::from(f32::MAX), &taps);
        assert!(extreme.is_finite());
        channel.history.reset();
        let next = channel.process(0.5, &taps);
        assert_eq!(next, 0.5);
    }

    #[test]
    fn the_first_sample_reaches_the_one_frame_tap() {
        for precision in [Precision::Single, Precision::Double] {
            let mut state = State::default();
            for _ in 0..2 {
                let mut left = [1.0, 0.0];
                let mut right = [-0.5, 0.0];
                state.render(precision, 44100., &[1., 0., 1., 1.], &mut left, &mut right);
                // On frame two only the subtracted tap has advanced from
                // delay one to delay two. Its partner still reads the impulse.
                assert!((left[1] - 0.05).abs() < 1e-7, "{precision:?} {left:?}");
                assert!((right[1] + 0.025).abs() < 1e-7, "{precision:?} {right:?}");
                state.reset();
            }
        }
    }

    #[test]
    fn loud_alternating_input_cannot_turn_attenuation_into_positive_feedback() {
        for single in [false, true] {
            let mut effect = (DESCRIPTOR.create)();
            let mut left = [0.0; 512];
            let mut right = left;
            for block in 0..128 {
                if block < 32 {
                    for pair in left.chunks_exact_mut(2) {
                        pair.copy_from_slice(&[4096., -4096.]);
                    }
                    right.fill(-3072.);
                } else {
                    left.fill(0.);
                    right.fill(0.);
                }
                let params = &[1., 0., 1., 1.];
                if single {
                    effect.process_f32(44100., params, &mut left, &mut right);
                } else {
                    effect.process(44100., params, &mut left, &mut right);
                }
                for &sample in left.iter().chain(&right) {
                    assert!(sample.is_finite(), "block {block} single={single}");
                    if block > 120 {
                        assert!(sample.abs() < 1e-4, "late tail {sample}");
                    }
                }
            }
        }
    }
}
