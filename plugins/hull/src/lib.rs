//! Hull · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 2, State, 96000>,
        2,
    >,
    metadata::METADATA
);

type Frame = [f64; 2];

// Sum complete, nonoverlapping groups once. The partial groups at
// either edge still use exactly the requested frames. Each group is
// built from zero so that roundoff and large peaks expire with it.
#[derive(Debug, Default)]
struct Averages {
    input: History<Frame, 2048>,
    groups: History<Frame, 64>,
    current: Frame,
    used: usize,
}

impl Averages {
    fn push(&mut self, x: Frame) {
        self.input.push(x);
        self.current = add(self.current, x);
        self.used += 1;
        if self.used == 32 {
            self.groups.push(self.current);
            self.used = 0;
            self.current = [0.; 2];
        }
    }

    #[inline]
    fn sum(&self, count: usize) -> Frame {
        let groups = count.saturating_sub(self.used) / 32;
        let start = if self.used <= count {
            self.used + groups * 32
        } else {
            0
        };
        let partial = if start == 0 { [0.; 2] } else { self.current };
        let total = (0..groups).fold(partial, |acc, i| add(acc, self.groups.at(i)));
        (start..count).fold(total, |acc, i| add(acc, self.input.at(i)))
    }

    fn reset(&mut self) {
        self.input.reset();
        self.groups.reset();
        self.current = [0.; 2];
        self.used = 0;
    }
}

#[derive(Debug, Default)]
struct State {
    // The longest average includes the current frame and 2,000 older frames.
    input: Averages,
    estimates: History<Frame, 64>,
    noise: noise::Stereo,
}

/// Include the fraction of the oldest frame covered by this window.
/// Rounding all three lengths after the control ramp can still switch
/// two of the averages at once, especially at the first 1→2 change.
struct Window {
    whole: usize,
    fraction: f64,
    reciprocal: f64,
}

impl Window {
    fn new(length: f64) -> Self {
        Self {
            whole: length as usize,
            fraction: length.fract(),
            reciprocal: 1. / length,
        }
    }

    #[inline]
    fn mean(&self, mut sum: Frame, oldest: impl FnOnce(usize) -> Frame) -> Frame {
        if self.fraction > 0. {
            let extra = oldest(self.whole);
            for (x, sample) in sum.iter_mut().zip(extra) {
                *x += sample * self.fraction;
            }
        }
        sum.map(|x| x * self.reciprocal)
    }
}

struct Windows {
    long: Window,
    short: Window,
    smoothing: Window,
}

impl Windows {
    fn new(frequency: f64, rate: f64) -> Self {
        let scale = ((1.0 / 96000.0) * rate).min(1.0);
        let depth = frequency.powf(3.0) * scale;
        Self {
            long: Window::new(depth * 2000.0 + 1.0),
            short: Window::new(depth * 1000.0 + 1.0),
            // Keep the original 45-frame limit and final impulse age.
            smoothing: Window::new(((depth * 2000.0).sqrt() + 1.0).min(45.0)),
        }
    }
}

fn add(a: Frame, b: Frame) -> Frame {
    [a[0] + b[0], a[1] + b[1]]
}

impl State {
    fn low_pass(&mut self, input: Frame, windows: &Windows) -> Frame {
        self.input.push(input);
        let average =
            |window: &Window| window.mean(self.input.sum(window.whole), |i| self.input.input.at(i));
        let recent = average(&windows.short);
        let total = average(&windows.long);
        let estimate = std::array::from_fn(|ch| recent[ch] + (recent[ch] - total[ch]));
        self.estimates.push(estimate);
        let smooth =
            (0..windows.smoothing.whole).fold([0.; 2], |sum, i| add(sum, self.estimates.at(i)));
        windows.smoothing.mean(smooth, |i| self.estimates.at(i))
    }
}

impl airwindows_dsp::resample::Direct<2> for State {
    fn direct(input: [f64; 2], p: &[f32; 2]) -> [f64; 2] {
        let dry = (2. * f64::from(p[1])).min(1.);
        input.map(|x| x * dry)
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.input.reset();
        self.estimates.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, brightness] = params.map(f64::from);
        let windows = Windows::new(frequency, sample_rate);
        let wet = -(brightness * 2.0 - 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let low = self.low_pass(dry, &windows);
            let frame = std::array::from_fn(|ch| {
                if wet > 0.0 {
                    low[ch] * wet + dry[ch] * (1.0 - wet)
                } else {
                    (dry[ch] - low[ch]) * wet.abs() + dry[ch] * (1.0 + wet)
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn grouped_sums_expire_large_peaks_and_track_moving_edges_across_wraps() {
    let mut history = Averages::default();
    history.push([1e24, -1e24]);
    for i in 1..5000 {
        let x = (i as f64 * 0.791).sin();
        history.push([x, x * -0.3]);
        for n in [1, 31, 32, 33, (i * 719) % 2001 + 1, 2001] {
            if n > i {
                continue;
            }
            let direct = (0..n).fold([0.; 2], |sum, j| add(sum, history.input.at(j)));
            let actual = history.sum(n);
            for ch in 0..2 {
                assert!((actual[ch] - direct[ch]).abs() < 1e-11, "{i} {n} {ch}");
            }
        }
    }
    history.reset();
    assert_eq!(history.sum(2001), [0.; 2]);
}
