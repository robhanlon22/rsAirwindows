//! PurestEcho · Airwindows (MIT)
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

// Keep the original time mapping. The furthest center is 32668 samples
// back, with a fractional contribution from the sample on either side.
const TIME_SCALE: f64 = 32_701.0; // floor(65535 * 0.499)
type Echoes = History<[f64; 2], 32_768>;

#[derive(Debug, Default)]
struct State {
    history: Echoes,
    noise: noise::Stereo,
}

struct Tap {
    position: usize,
    level: f64,
    before: f64,
    after: f64,
}

impl Tap {
    fn new(offset: f64, level: f64) -> Self {
        let position = offset as usize;
        let fraction = offset - position as f64;
        Self {
            position,
            level,
            before: (1.0 - fraction) * level,
            after: fraction * level,
        }
    }
}

fn echoes(history: &Echoes, taps: &[Tap; 4]) -> [f64; 2] {
    let mut sum = [0.0; 2];
    let mut add = |delay, level| {
        let [left, right] = history.at(delay);
        sum[0] += left * level;
        sum[1] += right * level;
    };
    // Accumulate side samples first, then centers, from longest to shortest.
    for tap in taps {
        add(tap.position.saturating_sub(1), tap.before);
        add(tap.position + 1, tap.after);
    }
    for tap in taps {
        add(tap.position, tap.level);
    }
    sum
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [time, a, b, c, d] = params.map(f64::from);
        let span = TIME_SCALE * (time.powf(2.0) * 0.999);
        let taps = [
            Tap::new(span, d),
            Tap::new(span * 0.75, c),
            Tap::new(span * 0.5, b),
            Tap::new(span * 0.25, a),
        ];
        let gain = 1.0 / (1.0 + a + b + c + d);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.history.push(dry.map(|sample| sample * (gain * 0.5)));
            let wet = echoes(&self.history, &taps);
            let frame = std::array::from_fn(|i| dry[i] * gain + wet[i]);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_impulse_is_lost_at_the_first_or_next_wrap() {
        // At maximum Time, Tap 4 is centered on frame 32668. Its two
        // neighbors carry the other half of the echo's gain.
        let delay = 32668;
        for single in [false, true] {
            let mut effect = (DESCRIPTOR.create)();
            let mut left = vec![0.; 65_536];
            let mut right = left.clone();
            for start in [0, 32_702, 32_768] {
                left[start] = 1.;
                right[start] = -0.5;
            }
            let params = &[1., 0., 0., 0., 1.];
            for (l, r) in left.chunks_mut(127).zip(right.chunks_mut(127)) {
                if single {
                    effect.process_f32(44100., params, l, r);
                } else {
                    effect.process(44100., params, l, r);
                }
            }
            for start in [0, 32_702, 32_768] {
                let at = start + delay;
                for (samples, level) in [(&left, 1.0), (&right, -0.5)] {
                    let total: f64 = samples[at - 1..=at + 1].iter().sum();
                    assert!(
                        (samples[at] - level * 0.25).abs() < 1e-6,
                        "frame {at} got {}",
                        samples[at]
                    );
                    assert!((total - level * 0.5).abs() < 1e-6, "frame {at} sum {total}");
                }
            }
        }
    }
}
