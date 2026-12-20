//! ADT · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::modulation, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 6, 0b110101>, metadata::METADATA);

#[derive(Debug)]
struct State {
    line: modulation::ModulatedDelay<4800>,
    offset_a: f64,
    offset_b: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            line: Default::default(),
            offset_a: 9001.0,
            offset_b: 9001.0,
            noise: noise::Stereo::default(),
        }
    }
}

fn drive(input: f64, gain: f64) -> f64 {
    let sample = if gain > 0.0 { input / gain } else { input };
    let sample = sample.clamp(-1.2533141373155, 1.2533141373155);
    let magnitude = sample.abs();
    (sample * magnitude).sin() / if magnitude == 0.0 { 1.0 } else { magnitude }
}

fn approach(delay: &mut f64, target: f64) {
    if *delay == target || (*delay - target).abs() > 1000.0 {
        *delay = target;
        return;
    }
    // A glide to a whole sample can stall just below it. The tap
    // would then apply its curvature correction one sample early.
    let next = (*delay * 999.0 + target) / 1000.0;
    *delay = if next == *delay { target } else { next };
    // Leave exponent headroom for a quiet sample multiplied by
    // this fraction, even before the offset itself becomes subnormal.
    if *delay < 2.0 * f64::MIN_POSITIVE / noise::DENORMAL_THRESHOLD {
        *delay = 0.;
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.line.reset();
        self.offset_a = 9001.0;
        self.offset_b = 9001.0;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [headroom, a, level_a, b, level_b, output] = params.map(f64::from);
        let gain = headroom * 1.272;
        let output = output * 2.0;
        let targets = [a, b].map(metadata::delay);
        for (l, r) in left.iter_mut().zip(right) {
            // Headroom divides before recording and multiplies after playback.
            // Raising it can bring the input noise guard back as a loud echo.
            let input = [*l, *r].map(|x| drive(noise::flush_tiny(x), gain));
            approach(&mut self.offset_a, targets[0]);
            approach(&mut self.offset_b, targets[1]);
            self.line.record(input);
            let voices = [
                (self.offset_a, level_a - 0.5),
                (self.offset_b, level_b - 0.5),
            ];
            let mut sum = [0.0; 2];
            for (offset, level) in voices {
                if level != 0.0 {
                    let tap = self.line.tap(offset);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glides_reach_the_whole_sample_and_keep_the_next_jump_threshold() {
        let delay = |x: f32| f64::from(x).powf(4.0) * 4790.;
        let held = delay(0.83879);
        let mut offset = held;
        approach(&mut offset, held);
        assert_eq!(offset, held);
        for target in [4790., delay(0.9885033)] {
            let mut offset = delay(0.95);
            let previous = offset;
            approach(&mut offset, target);
            assert!(previous < offset && offset < target);
            for _ in 0..32768 {
                approach(&mut offset, target);
            }
            assert_eq!(offset, target);
            if target < 4790. {
                let next = delay(0.9293715);
                assert!(target - next > 1000.);
                approach(&mut offset, next);
                assert_eq!(offset, next);
            }
        }
    }

    #[test]
    fn raising_headroom_can_recall_an_attack_but_cannot_create_one() {
        for impulse_amplitude in [0., 1e-8] {
            let mut state = State::default();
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
        approach(&mut delay, 0.);
        assert_eq!(delay, 0.);
    }
}
