//! Meltdown · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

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

struct State {
    previous: [f64; 2],
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            previous: [1.0; 2],
            noise: Default::default(),
        }
    }
}

struct Ramp {
    start: f64,
    target: f64,
    peak: usize,
}
impl Ramp {
    fn scan(block: &[f64], previous: f64, wet: f64) -> Self {
        let inverse = |x: f64| if x > 0.0 { 1.0 / x } else { x };
        let mut start = inverse(previous);
        let window = (0.16180339887498948 * block.len() as f64) as usize;
        let mut peak = 0;
        let mut maximum = 0.0;
        for (index, sample) in block.iter().enumerate() {
            // The render path replaces samples below this threshold with
            // noise. Inverting their raw levels could amplify it to full
            // scale or even overflow when the whole tail is subnormal.
            let level = sample.abs();
            if level < noise::DENORMAL_THRESHOLD {
                continue;
            }
            if index >= block.len() - window {
                start = start.max(level);
            }
            if level > maximum {
                maximum = level;
                peak = index + 1;
            }
        }
        Self {
            start: inverse(start),
            target: inverse(maximum.max(1.0 - wet)),
            peak,
        }
    }
    fn apply(&self, sample: f64, seed: u32, frame: usize, wet: f64) -> f64 {
        // Never normalize the substitute noise. A quiet but real peak can
        // otherwise turn leading silence into full-scale positive samples.
        if sample.abs() < noise::DENORMAL_THRESHOLD {
            return noise::denormal(sample, seed) * (1.0 - wet);
        }
        // Both frame and peak are one-based. Interpolate in floating point so
        // pre-peak samples approach the target instead of jumping to it.
        let gain = if frame < self.peak {
            self.start + (self.target - self.start) * (frame as f64 / self.peak as f64)
        } else {
            self.target
        };
        (sample * gain).clamp(-1.0, 1.0) * wet + sample * (1.0 - wet)
    }
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let wet = 1.0 - (1.0 - f64::from(params[0])).powf(3.0);
        let a = Ramp::scan(left, self.previous[0], wet);
        let b = Ramp::scan(right, self.previous[1], wet);
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let frame = [
                a.apply(*l, self.noise.left, i + 1, wet),
                b.apply(*r, self.noise.right, i + 1, wet),
            ];
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
        self.previous = [a.target, b.target];
    }
}
#[cfg(test)]
mod tests {
    use super::{Kernel, State};
    #[test]
    fn lookahead_interpolates_before_each_channels_peak() {
        let mut left = [0.25, 0.25, 0.25, 2.0, 0.25];
        let mut right = [0.25, 2.0, 0.25, 0.25, 0.25];
        State::default().render(
            airwindows_dsp::Precision::Double,
            44100.0,
            &[1.0],
            &mut left,
            &mut right,
        );
        assert_eq!(left, [0.21875, 0.1875, 0.15625, 1.0, 0.125]);
        assert_eq!(right, [0.1875, 1.0, 0.125, 0.125, 0.125]);
    }

    #[test]
    fn silence_stays_quiet_before_and_after_a_tiny_peak() {
        for single in [false, true] {
            let mut processor = (super::DESCRIPTOR.create)();
            for peak in [1e-12, 0.5] {
                let mut left = [0.0, 0.0, 0.0, 0.0, peak];
                let mut right = [-peak, 0.0, 0.0, 0.0, 0.0];
                if single {
                    processor.process_f32(44100.0, &[1.0], &mut left, &mut right);
                } else {
                    processor.process(44100.0, &[1.0], &mut left, &mut right);
                }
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
                let mut left = [level; 32];
                let mut right = [-level; 32];
                left[31] *= 2.0;
                right[31] *= 2.0;
                let mut zero_l = [0.0; 32];
                let mut zero_r = [0.0; 32];
                silent.render(precision, 44100.0, &[1.0], &mut zero_l, &mut zero_r);
                processor.render(precision, 44100.0, &[1.0], &mut left, &mut right);
                assert_eq!(left, zero_l);
                assert_eq!(right, zero_r);
            }
        }
    }
}
