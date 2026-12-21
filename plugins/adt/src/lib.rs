//! ADT · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Precision,
    delay::modulation,
    math, noise,
    ramp::{self, Crossfade},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = ramp::Continuous<ramp::Batched<State>, 6, 0b110101>;

#[derive(Debug, Default)]
struct State {
    grid: airwindows_dsp::delay::DelayGrid,
    // The last curved read uses design tap 4793 at up to 192 kHz.
    line: modulation::ModulatedDelay<20_872>,
    heads: [Crossfade<f64>; 2],
    banks: [[airwindows_dsp::delay::TapBank<1, 4>; 2]; 2],
    noise: noise::Stereo,
}

fn drive(input: f64, gain: f64) -> f64 {
    // The output is muted at zero headroom, but the recording still
    // plays back when it opens. Store the limit as gain approaches zero.
    const LIMIT: f64 = 1.2533141373155;
    let sample = if gain > 0. {
        (input / gain).clamp(-LIMIT, LIMIT)
    } else if input != 0. {
        LIMIT.copysign(input)
    } else {
        0.
    };
    let magnitude = sample.abs();
    (sample * magnitude).sin() / if magnitude == 0.0 { 1.0 } else { magnitude }
}

fn approach(mut delay: f64, target: f64, step: f64) -> Option<f64> {
    if (delay - target).abs() > 1000. {
        return None;
    }
    // Stop exactly at the requested tap when the glide stalls.
    let next = delay + (target - delay) * step;
    delay = if next == delay { target } else { next };
    // Leave exponent headroom for a quiet sample multiplied by
    // this fraction, even before the offset itself becomes subnormal.
    if delay < 2.0 * f64::MIN_POSITIVE / noise::DENORMAL_THRESHOLD {
        delay = 0.;
    }
    Some(delay)
}

impl ramp::Segments<6> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            grid: Default::default(),
            line: modulation::ModulatedDelay::prepared(c),
            heads: Default::default(),
            banks: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.line.reset();
        self.heads = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 6>>,
    ) {
        let scale = math::scale(rate);
        let grid = self.grid.retune(rate);
        let step = 1. - 0.999_f64.powf(1. / scale);
        for (params, left, right) in segments {
            let [headroom, a, level_a, b, level_b, output] = params.map(f64::from);
            let gain = headroom * 1.272;
            let output = output * 2.0;
            let targets = [a, b].map(metadata::delay);
            for (l, r) in left.iter_mut().zip(right) {
                // Headroom divides before recording and multiplies after playback.
                // Raising it can bring the input noise guard back as a loud echo.
                let input = [*l, *r].map(|x| drive(noise::flush_tiny(x), gain));
                self.line.record(input);
                let mut sum = [0.; 2];
                for (((head, target), level), [old, new]) in self
                    .heads
                    .iter_mut()
                    .zip(targets)
                    .zip([level_a - 0.5, level_b - 0.5])
                    .zip(&mut self.banks)
                {
                    let (from, to, mix) = head.glide(target, rate, |x, y| approach(x, y, step));
                    if level != 0. {
                        let first = self.line.tap_on(from, grid, old);
                        let tap = if from == to {
                            first
                        } else {
                            math::mix(first, self.line.tap_on(to, grid, new), mix)
                        };
                        for ch in 0..2 {
                            sum[ch] += tap[ch] * level;
                        }
                    }
                }
                let frame = std::array::from_fn(|ch| {
                    let wet = (input[ch] + sum[ch]).clamp(-1.0, 1.0).asin() * gain;
                    if output < 1.0 { wet * output } else { wet }
                });
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_dsp::Kernel;

    #[test]
    fn glides_reach_the_whole_sample_and_keep_the_next_jump_threshold() {
        let delay = |x: f32| f64::from(x).powf(4.0) * 4790.;
        let held = delay(0.83879);
        let mut offset = held;
        offset = approach(offset, held, 0.001).unwrap();
        assert_eq!(offset, held);
        for target in [4790., delay(0.9885033)] {
            let mut offset = delay(0.95);
            let previous = offset;
            offset = approach(offset, target, 0.001).unwrap();
            assert!(previous < offset && offset < target);
            for _ in 0..32768 {
                offset = approach(offset, target, 0.001).unwrap();
            }
            assert_eq!(offset, target);
            if target < 4790. {
                let next = delay(0.9293715);
                assert!(target - next > 1000.);
                assert_eq!(approach(offset, next, 0.001), None);
            }
        }
    }

    #[test]
    fn jumping_a_voice_overlaps_the_two_recordings() {
        for rate in [44100., 96000., 192000.] {
            let mut state = ramp::Batched::<State>::default();
            let mut run = |time: f32, frame: f64, n: usize| {
                let mut l = vec![frame; n];
                state.render(
                    Precision::Double,
                    rate,
                    &[1., time, 1., 0., 0.5, 0.5],
                    &mut l,
                    &mut vec![frame; n],
                );
                l
            };
            run(0., 0.125, (rate * 0.12) as usize);
            run(0., -0.125, 16);
            let change = run(1., -0.125, (rate * 0.003) as usize);
            let reference = drive(0.125, 1.272);
            for (i, v) in change.into_iter().enumerate() {
                let weight = (500. * (i + 1) as f64 / rate).min(1.);
                let expected = 2. * reference * (weight - 1.);
                assert!(((v / 1.272).sin() - expected).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn raising_headroom_can_recall_an_attack_but_cannot_create_one() {
        for impulse_amplitude in [0., 1e-8] {
            let mut state = ramp::Batched::<State>::default();
            let mut left = [0.; 512];
            let mut right = left;
            left[0] = impulse_amplitude;
            for (gain, range) in [(1e-8, 0..64), (1., 64..512)] {
                state.render(
                    Precision::Double,
                    44_100.,
                    &[gain, 0.5, 1., 0.5, 0.5, 0.5],
                    &mut left[range.clone()],
                    &mut right[range],
                );
            }
            assert_eq!(right, [0.; 512]);
            if impulse_amplitude == 0. {
                assert_eq!(left, [0.; 512]);
            } else {
                assert!(left[298..302].iter().any(|s| s.abs() > 0.1));
            }
        }
    }

    #[test]
    fn the_last_step_to_a_zero_delay_settles() {
        let mut delay = f64::MIN_POSITIVE / super::noise::DENORMAL_THRESHOLD;
        delay = approach(delay, 0., 0.001).unwrap();
        assert_eq!(delay, 0.);
    }
}
