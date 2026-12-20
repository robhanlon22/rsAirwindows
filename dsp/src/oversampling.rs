//! Cascaded 2× half-band FIR stages. Each channel owns its delay lines.
//! In one phase all coefficients except the center are zero. The other
//! phase uses symmetric pairs with unity DC gain.
const HISTORY: usize = 64;

#[derive(Debug)]
struct HalfBand {
    center: usize,
    weights: &'static [f64],
}

// The Kaiser window uses I0(beta * sqrt(1 - x²)). Work with the
// squared argument throughout so the taps are computed at compile time.
const fn bessel_i0_squared(argument_squared: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    let mut order = 1;
    while order <= 32 {
        term *= argument_squared / (4 * order * order) as f64;
        sum += term;
        order += 1;
    }
    sum
}

const fn kaiser<const N: usize>(center: usize, beta: f64) -> [f64; N] {
    assert!(center.div_ceil(2) == N && 2 * N <= HISTORY);
    let mut taps = [0.0; N];
    let mut sum = 0.0;
    let mut i = 0;
    while i < N {
        let distance = 2 * (N - i) - 1;
        let x = distance as f64 / center as f64;
        let window = bessel_i0_squared(beta * beta * (1.0 - x * x));
        // At the odd offsets, sin(πd/2) alternates between +1 and -1.
        let sign = if distance % 4 == 1 { 1.0 } else { -1.0 };
        taps[i] = sign * window / distance as f64;
        sum += 2.0 * taps[i];
        i += 1;
    }
    i = 0;
    while i < N {
        taps[i] /= sum;
        i += 1;
    }
    taps
}

// Paired interpolation and decimation contribute center / 2^stage
// host samples per stage, with stage one operating at twice the host rate.
const DRIVE: &[HalfBand] = &[
    HalfBand {
        center: 64,
        weights: &kaiser::<32>(64, 9.8),
    },
    HalfBand {
        center: 32,
        weights: &kaiser::<16>(32, 10.5),
    },
    HalfBand {
        center: 16,
        weights: &kaiser::<8>(16, 9.0),
    },
];
const SLEW: &[HalfBand] = &[
    HalfBand {
        center: 49,
        weights: &kaiser::<25>(49, 8.6),
    },
    HalfBand {
        center: 22,
        weights: &kaiser::<11>(22, 7.8),
    },
];

const fn latency(filters: &[HalfBand], stages: usize) -> usize {
    let mut total = 0;
    let mut level = 0;
    while level < stages {
        total += filters[level].center >> level;
        level += 1;
    }
    total
}

pub const fn slew_latency(stages: usize) -> usize {
    latency(SLEW, stages)
}

pub const fn drive_latency(stages: usize) -> usize {
    latency(DRIVE, stages)
}

#[derive(Debug)]
struct History {
    samples: [f64; HISTORY],
    start: usize,
}

impl Default for History {
    fn default() -> Self {
        Self {
            samples: [0.0; HISTORY],
            start: 0,
        }
    }
}

impl History {
    fn push(&mut self, x: f64) {
        self.start = self.start.wrapping_sub(1) & (HISTORY - 1);
        self.samples[self.start] = x;
    }

    fn tap(&self, offset: usize) -> f64 {
        self.samples[(self.start + offset) & (HISTORY - 1)]
    }

    fn interpolate(&self, weights: &[f64]) -> f64 {
        let last = 2 * weights.len() - 1;
        weights
            .iter()
            .enumerate()
            .map(|(i, weight)| weight * (self.tap(i) + self.tap(last - i)))
            .sum()
    }
}

const MIDPOINT_DELAY: usize = SLEW[0].center / 2;

/// Resolve a crossing on either side of a short treble peak. Above
/// twice the 44.1 kHz design rate the host supplies that spacing.
pub fn midpoint_latency(rate: f64) -> u32 {
    if rate < 88200. {
        MIDPOINT_DELAY as u32
    } else {
        0
    }
}

/// Feed the prior midpoint and the actual sample to a slope follower.
/// Take its endpoint directly. Another filter after the follower would
/// both change the step bound and smear transients it passed unchanged.
#[derive(Debug)]
pub struct Midpoints<T, const N: usize> {
    inner: T,
    input: [History; 2],
    controls: [[f32; N]; MIDPOINT_DELAY],
    rate: f64,
    index: usize,
}

impl<T: Default, const N: usize> Default for Midpoints<T, N> {
    fn default() -> Self {
        Self {
            inner: T::default(),
            input: Default::default(),
            controls: [[0.; N]; MIDPOINT_DELAY],
            rate: 0.,
            index: 0,
        }
    }
}

impl<T: crate::Kernel<N>, const N: usize> crate::Kernel<N> for Midpoints<T, N> {
    fn reset(&mut self) {
        self.inner.reset();
        self.input = Default::default();
        self.rate = 0.;
        self.index = 0;
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if self.rate != rate {
            self.input = Default::default();
            self.controls.fill(*params);
            self.index = 0;
            self.rate = rate;
        }
        if midpoint_latency(rate) == 0 {
            self.inner.render(precision, rate, params, left, right);
            return;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let mut pair = |ch: usize, value: f64| {
                let history = &mut self.input[ch];
                history.push(value);
                [
                    history.interpolate(SLEW[0].weights),
                    history.tap(MIDPOINT_DELAY),
                ]
            };
            let mut a = pair(0, *l);
            let mut b = pair(1, *r);
            let settings = std::mem::replace(&mut self.controls[self.index], *params);
            self.index = (self.index + 1) % MIDPOINT_DELAY;
            self.inner.render(
                crate::Precision::Double,
                2. * rate,
                &settings,
                &mut a,
                &mut b,
            );
            *l = a[1];
            *r = b[1];
        }
    }
}

#[derive(Debug, Default)]
struct Stage {
    input: History,
    even: History,
    odd: History,
}

impl Stage {
    fn up(&mut self, x: f64, filter: &HalfBand) -> [f64; 2] {
        self.input.push(x);
        let direct = self.input.tap(filter.center / 2);
        let between = self.input.interpolate(filter.weights);
        if filter.center.is_multiple_of(2) {
            [direct, between]
        } else {
            [between, direct]
        }
    }

    fn down(&mut self, [a, b]: [f64; 2], filter: &HalfBand) -> f64 {
        // The output is sampled on even ticks. The new odd sample belongs
        // to the following interval and must enter the history afterwards.
        self.even.push(a);
        let (direct, between) = if filter.center.is_multiple_of(2) {
            (&self.even, &self.odd)
        } else {
            (&self.odd, &self.even)
        };
        let result = 0.5 * (direct.tap(filter.center / 2) + between.interpolate(filter.weights));
        self.odd.push(b);
        result
    }
}

#[derive(Debug)]
pub struct Oversampler {
    filters: &'static [HalfBand],
    stages: [Stage; 3],
}

impl Default for Oversampler {
    fn default() -> Self {
        Self {
            filters: DRIVE,
            stages: Default::default(),
        }
    }
}

impl Oversampler {
    pub fn slew() -> Self {
        Self {
            filters: SLEW,
            stages: Default::default(),
        }
    }

    /// Keep the chosen half-band filters and clear their sample histories.
    pub fn reset(&mut self) {
        for stage in &mut self.stages[..self.filters.len()] {
            *stage = Stage::default();
        }
    }

    pub fn process(
        &mut self,
        stages: usize,
        x: f64,
        mut transform: impl FnMut(usize, f64) -> f64,
    ) -> f64 {
        self.process_phases(stages, x, |samples| {
            for (phase, sample) in samples.iter_mut().enumerate() {
                *sample = transform(phase, *sample);
            }
        })
    }

    /// Process the synchronous phases together when each one has
    /// independent state but all use the same filter coefficients.
    #[inline]
    pub fn process_phases(
        &mut self,
        stages: usize,
        x: f64,
        transform: impl FnOnce(&mut [f64]),
    ) -> f64 {
        let mut samples = [0.0; 8];
        samples[0] = x;
        let filters = &self.filters[..stages];
        for (level, filter) in filters.iter().enumerate() {
            let input = samples;
            for (i, &sample) in input[..1 << level].iter().enumerate() {
                let [a, b] = self.stages[level].up(sample, filter);
                samples[2 * i] = a;
                samples[2 * i + 1] = b;
            }
        }
        transform(&mut samples[..1 << stages]);
        for (level, filter) in filters.iter().enumerate().rev() {
            for i in 0..1 << level {
                let pair = [samples[2 * i], samples[2 * i + 1]];
                samples[i] = self.stages[level].down(pair, filter);
            }
        }
        samples[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_has_unity_gain_and_integer_group_delay() {
        for (make, delays) in [
            (
                Oversampler::default as fn() -> Oversampler,
                &[0_usize, 64, 80, 84][..],
            ),
            (Oversampler::slew, &[0, 49, 60][..]),
        ] {
            for (level, &delay) in delays.iter().enumerate() {
                let mut resampler = make();
                // Warm every history, then check that a reset preserves
                // this filter's gain and delay with no residual signal.
                for _ in 0..HISTORY {
                    resampler.process(level, 0.5, |_, x| x);
                }
                resampler.reset();
                let impulse: [f64; 200] = std::array::from_fn(|i| {
                    resampler.process(level, if i == 0 { 1.0 } else { 0.0 }, |_, x| x)
                });
                assert!((impulse.iter().sum::<f64>() - 1.0).abs() < 1e-12);
                assert!(impulse[delay] > 0.9);
                for i in 0..delay {
                    assert!((impulse[i] - impulse[2 * delay - i]).abs() < 1e-12);
                }
            }
        }
    }
}
