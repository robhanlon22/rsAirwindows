//! Meltdown · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

struct State {
    previous: [f64; 2],
    scan: Option<Scan>,
    mix: ramp::Gains<1>,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            previous: [1.; 2],
            scan: None,
            mix: Default::default(),
            noise: Default::default(),
        }
    }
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

// The peak and tail belong to the callback, even if the host adapter
// needs several passes through its scratch buffer to write the output.
struct Scan {
    peaks: [Peak; 2],
    position: usize,
    frames: usize,
}

impl Scan {
    fn new(input: impl ExactSizeIterator<Item = [f64; 2]>, previous: [f64; 2]) -> Self {
        let frames = input.len();
        let tail = (0.16180339887498948 * frames as f64) as usize;
        let mut peaks = [Peak::default(), Peak::default()];
        for (i, [l, r]) in input.enumerate() {
            let in_tail = i >= frames - tail;
            peaks[0].observe(l.abs(), i + 1, in_tail);
            peaks[1].observe(r.abs(), i + 1, in_tail);
        }
        for (peak, last) in peaks.iter_mut().zip(previous) {
            peak.start = inverse(inverse(last).max(peak.tail));
        }
        Self {
            peaks,
            position: 0,
            frames,
        }
    }
}

impl Kernel<1> for State {
    fn scan_block(&mut self, input: &mut dyn ExactSizeIterator<Item = [f64; 2]>) {
        self.scan = Some(Scan::new(input, self.previous));
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        &[control]: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if left.is_empty() {
            return;
        }
        let mut scan = self.scan.take().unwrap_or_else(|| {
            let input = left.iter().zip(&*right).map(|(&l, &r)| [l, r]);
            Scan::new(input, self.previous)
        });
        // Smooth inside the second pass. Splitting the scan into
        // one-frame calls during an edit would change the compressor.
        let mut mix = self.mix.block([f64::from(control)], rate);
        for (l, r) in left.iter_mut().zip(right) {
            scan.position += 1;
            let wet = 1. - (1. - f64::from(mix()[0] as f32)).powf(3.);
            let frame = [
                scan.peaks[0].apply(*l, self.noise.left, scan.position, wet),
                scan.peaks[1].apply(*r, self.noise.right, scan.position, wet),
            ];
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
        if scan.position < scan.frames {
            self.scan = Some(scan);
        } else {
            self.previous = scan.peaks.map(|peak| peak.target);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Kernel, State};
    const N: usize = 256;
    fn window(prefix: [f64; 5]) -> [f64; N] {
        let mut audio = [0.0; N];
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
        assert_eq!(left[..5], [0.21875, 0.1875, 0.15625, 1.0, 0.125]);
        assert_eq!(right[..5], [0.1875, 1.0, 0.125, 0.125, 0.125]);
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
    fn callback_size_selects_the_peak_without_delaying_dry_or_wet_audio() {
        for rate in [44_100., 47_999.75, 48_000., 96_000., 192_000.] {
            for single in [false, true] {
                for n in [1, 17, 64, 257, 1024] {
                    let mut processor = (super::DESCRIPTOR.create)();
                    let mut run = |wet, level, width| {
                        let mut l = vec![level; width];
                        let mut r = vec![-level; width];
                        if single {
                            processor.process_f32(rate, &[wet], &mut l, &mut r);
                        } else {
                            processor.process(rate, &[wet], &mut l, &mut r);
                        }
                        (l, r)
                    };
                    let (l, r) = run(1., 0.25, n);
                    assert!(l.iter().all(|x| (x - 1.).abs() < 2e-7));
                    assert!(r.iter().all(|x| (x + 1.).abs() < 2e-7));
                    let (l, _) = run(1., 0.125, n + 1);
                    assert!((l[0] - 1.).abs() < 2e-7);
                    let (l, _) = run(0., 0.125, 1024);
                    assert!(l[0] > 0.9 && (l[1023] - 0.125).abs() < 1e-7);
                    processor.reset();
                    let mut l = [0.5; 1];
                    processor.process(rate, &[0.], &mut l, &mut [-0.25]);
                    assert_eq!(l, [0.5]);
                }
            }
        }
    }

    #[test]
    fn a_later_peak_only_shapes_samples_in_its_own_block() {
        let mut state = State::default();
        let mut out = [0.25, 0.25, 0.25, 2.];
        let mut split = out;
        let render = |s: &mut State, x: &mut [f64]| {
            s.render(
                airwindows_dsp::Precision::Double,
                96_000.,
                &[1.],
                x,
                &mut [0.; 4][..x.len()],
            );
        };
        render(&mut state, &mut out);
        state.reset();
        render(&mut state, &mut split[..2]);
        render(&mut state, &mut split[2..]);
        assert_eq!(out, [0.21875, 0.1875, 0.15625, 1.]);
        assert_eq!(split, [1., 1., 0.5625, 1.]);
    }
}
