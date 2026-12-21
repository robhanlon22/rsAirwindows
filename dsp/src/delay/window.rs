//! Short FIRs on a fixed time grid. Move the weights when tuning instead
//! of interpolating every sample of every delay line during playback.
use super::FractionalTap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// One set of coefficients shared by channels and stages. N includes
/// interpolation support at the highest supported host rate.
#[derive(Debug, Clone)]
pub struct Weights<const N: usize> {
    values: [f64; N],
    length: usize,
}

impl<const N: usize> Default for Weights<N> {
    fn default() -> Self {
        Self {
            values: [0.; N],
            length: 1,
        }
    }
}

/// Trigonometric interpolation through N equally spaced frequency bins.
/// Grid size and storage are fixed when each caller is compiled.
#[derive(Debug)]
pub struct Grid<const N: usize> {
    scale: f64,
    omega: f64,
    cosine: f64,
    basis: [f64; N],
}

impl<const N: usize> Grid<N> {
    pub fn new(rate: f64) -> Self {
        Self::with_scale(rate, crate::math::scale(rate))
    }

    pub(crate) fn with_scale(rate: f64, scale: f64) -> Self {
        let spacing = if N == 7 {
            5120.
        } else {
            19500. / (N / 2) as f64
        };
        Self::spaced(rate, scale, spacing)
    }
    fn spaced(rate: f64, scale: f64, spacing: f64) -> Self {
        const {
            assert!(N >= 7 && N % 2 == 1);
        }
        let omega = std::f64::consts::PI * spacing / rate;
        let mut grid = Self {
            scale,
            omega,
            cosine: 0.,
            basis: [0.; N],
        };
        if scale.fract() != 0. {
            let mut products = [1.; N];
            for j in 1..N {
                products[j] = products[j - 1] * (omega * j as f64).sin();
            }
            grid.cosine = 2. * omega.cos();
            grid.basis = std::array::from_fn(|i| {
                let sign = if i % 2 == 0 { 1. } else { -1. };
                sign / (products[i] * products[N - 1 - i])
            });
        }
        grid
    }

    /// A sliding pitch head also needs the exact first moment. Correct
    /// the group delay at DC using a centered difference smoothed by
    /// four two-point averages, so the correction vanishes at Nyquist.
    pub fn moving(&self, age: usize) -> Kernel<N> {
        self.shifted(age as f64 * self.scale)
    }
    fn shifted(&self, frames: f64) -> Kernel<N> {
        let mut tap = self.frame(frames);
        if let Some(weights) = &mut tap.weights {
            let center = frames - tap.start as f64;
            let moment = weights
                .iter()
                .enumerate()
                .map(|(i, w)| i as f64 * w)
                .sum::<f64>();
            correct_moment(&mut weights[N / 2 - 3..], center - moment);
        }
        tap
    }

    pub fn tap(&self, age: usize) -> Kernel<N> {
        self.frame(age as f64 * self.scale)
    }
    #[inline(always)]
    fn frame(&self, frames: f64) -> Kernel<N> {
        if frames.fract() == 0. {
            return Kernel {
                start: frames as usize,
                weights: None,
            };
        }
        let start = (frames as usize).saturating_sub(N / 2);
        let x = (frames - start as f64) * self.omega;
        // Sine recurrence and prefix/suffix products avoid dividing by
        // a small sine as a moving head approaches a whole host frame.
        let mut factors = [0.; N];
        factors[0] = x.sin();
        factors[1] = (x - self.omega).sin();
        for i in 2..N {
            factors[i] = self.cosine * factors[i - 1] - factors[i - 2];
        }
        let mut weights = [1.; N];
        for i in 1..N {
            weights[i] = weights[i - 1] * factors[i - 1];
        }
        let mut suffix = 1.;
        for i in (0..N).rev() {
            weights[i] *= suffix * self.basis[i];
            suffix *= factors[i];
        }
        Kernel {
            start,
            weights: Some(weights),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Kernel<const N: usize> {
    start: usize,
    weights: Option<[f64; N]>,
}
impl<const N: usize> Kernel<N> {
    #[inline]
    pub fn read(&self, at: impl Fn(usize) -> f64) -> f64 {
        let Some(weights) = &self.weights else {
            return at(self.start);
        };
        weights
            .iter()
            .enumerate()
            .map(|(i, w)| w * at(self.start + i))
            .sum()
    }
    #[inline]
    fn stereo(&self, at: impl Fn(usize) -> [f64; 2]) -> [f64; 2] {
        let Some(weights) = &self.weights else {
            return at(self.start);
        };
        let mut out = [0.; 2];
        for (i, w) in weights.iter().enumerate() {
            let [l, r] = at(self.start + i);
            out[0] += w * l;
            out[1] += w * r;
        }
        out
    }
}

/// Causal short-window fit at DC, 5.12, 10.24 and 15.36 kHz.
pub type AudioGrid = Grid<7>;
pub type AudioTap = Kernel<7>;

/// A delay line has enough recorded audio to center a longer fit.
/// The treble of feedback and flanging effects depends on matching
/// phase as well as magnitude right up to the design Nyquist band.
/// Near the writer, shorten the fit to avoid extrapolating into
/// future audio. Direct and integer taps skip reconstruction entirely.
#[derive(Debug)]
pub struct DelayGrid {
    rate: f64,
    short: AudioGrid,
    wide: Option<(Grid<11>, Grid<25>)>,
    pub(super) lag: f64,
}

impl Default for DelayGrid {
    fn default() -> Self {
        Self::new(super::ALIGNMENT_HZ)
    }
}

impl DelayGrid {
    // Seven points suffice above 70 kHz. The longer fit below
    // that threshold holds the same upper shelf near Nyquist.
    const WIDE_BELOW: f64 = 70000.;
    /// Additional support beyond the integer part of a long delay.
    pub fn support(rate: f64) -> usize {
        if rate % super::ALIGNMENT_HZ == 0. {
            0
        } else if rate < Self::WIDE_BELOW {
            12
        } else {
            3
        }
    }

    pub fn new(rate: f64) -> Self {
        let scale = crate::math::scale(rate);
        let short = AudioGrid::spaced(rate, scale, 6400.);
        let wide = (rate < Self::WIDE_BELOW && scale.fract() != 0.)
            .then(|| (Grid::new(rate), Grid::new(rate)));
        Self {
            rate,
            short,
            wide,
            lag: 0.,
        }
    }

    /// A control sweep can divide the callback into one-frame renders.
    /// Only a host-rate change requires rebuilding the frequency basis.
    #[inline]
    pub fn retune(&mut self, rate: f64) -> &Self {
        if self.rate != rate {
            *self = Self {
                lag: self.lag,
                ..Self::new(rate)
            };
        }
        self
    }

    /// Frequency basis for any other rate-dependent parts of this head.
    pub fn rate(&self) -> f64 {
        self.rate
    }

    /// Whole multiples of the design rate need no filter. Both samples
    /// are already present, spaced by the number of host frames per tick.
    #[inline]
    pub fn exact_pair(&self, index: usize) -> Option<[usize; 2]> {
        (self.short.scale.fract() == 0.).then(|| {
            let step = self.short.scale as usize;
            let start = index * step + self.lag as usize;
            [start, start + step]
        })
    }

    pub(super) fn with_lag(mut self, lag: usize) -> Self {
        self.lag = lag as f64;
        self
    }
    pub fn tap(&self, age: usize) -> DelayTap {
        let frames = age as f64 * self.short.scale + self.lag;
        if frames.fract() != 0.
            && let Some((near, wide)) = &self.wide
        {
            if frames < 8. {
                DelayTap::Causal(near.shifted(frames))
            } else {
                DelayTap::Wide(wide.shifted(frames))
            }
        } else {
            DelayTap::Near(self.short.shifted(frames))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum DelayTap {
    Near(AudioTap),
    Causal(Kernel<11>),
    Wide(Kernel<25>),
}

impl Default for DelayTap {
    fn default() -> Self {
        Self::Near(AudioTap::default())
    }
}

impl DelayTap {
    #[inline]
    pub fn read(&self, at: impl Fn(usize) -> f64) -> f64 {
        match self {
            Self::Near(k) => k.read(at),
            Self::Causal(k) => k.read(at),
            Self::Wide(k) => k.read(at),
        }
    }
    #[inline]
    pub fn stereo(&self, at: impl Fn(usize) -> [f64; 2]) -> [f64; 2] {
        match self {
            Self::Near(k) => k.stereo(at),
            Self::Causal(k) => k.stereo(at),
            Self::Wide(k) => k.stereo(at),
        }
    }
}
/// The valid parts of a ring, ordered newest first. Most fractional
/// taps fit in a contiguous run. Check that once per tap so the dot
/// product never needs to wrap an index or inspect the write count.
#[derive(Debug, Clone, Copy)]
pub struct Recorded<'a, T> {
    newer: &'a [T],
    older: &'a [T],
    limit: usize,
}

impl<T: Copy + Default, const N: usize> super::History<T, N> {
    #[inline]
    pub fn recorded(&self, valid: usize) -> Recorded<'_, T> {
        Recorded::new(self.as_slices(), valid, usize::MAX)
    }
}

impl<T: Copy + Default, const N: usize> super::PreparedHistory<T, N> {
    #[inline]
    pub fn recorded(&self) -> Recorded<'_, T> {
        self.recorded_limit(self.filled)
    }

    /// Restrict reads to the portion that remains valid after a moving
    /// head changes the duration of its recording window.
    #[inline]
    pub fn recorded_limit(&self, valid: usize) -> Recorded<'_, T> {
        let (older, newer) = self.data.split_at(self.index);
        Recorded::new((newer, older), self.filled.min(valid), self.data.len())
    }
}

impl<'a, T: Copy + Default> Recorded<'a, T> {
    #[inline]
    fn new((newer, older): (&'a [T], &'a [T]), valid: usize, limit: usize) -> Self {
        Self {
            newer: &newer[..valid.min(newer.len())],
            older: &older[..valid.saturating_sub(newer.len())],
            limit,
        }
    }

    #[inline]
    fn tail(&self, age: usize) -> &[T] {
        if age < self.newer.len() {
            &self.newer[age..]
        } else {
            self.older.get(age - self.newer.len()..).unwrap_or_default()
        }
    }

    #[inline]
    fn at(&self, age: usize) -> T {
        self.tail(age).first().copied().unwrap_or_default()
    }

    #[inline]
    fn apply<const N: usize, const C: usize>(
        &self,
        k: &Kernel<N>,
        extract: impl Fn(T) -> [f64; C],
    ) -> [f64; C] {
        // A prepared ring must contain the entire support even when
        // its samples have not been written since reset.
        let end = k.start + if k.weights.is_some() { N } else { 1 };
        assert!(end <= self.limit, "tap exceeds prepared history");
        let Some(weights) = &k.weights else {
            return extract(self.at(k.start));
        };
        let run = self.tail(k.start);
        if run.is_empty() {
            return [0.; C];
        }
        // Match Iterator::sum in the mono path and the explicit zero
        // initialization in Kernel::stereo, including signed zeros.
        let mut out = if C == 1 { [-0.; C] } else { [0.; C] };
        let mut add = |w: f64, sample| {
            let frame = extract(sample);
            for c in 0..C {
                out[c] += w * frame[c];
            }
        };
        if let Some(frames) = run.first_chunk::<N>() {
            for (w, frame) in weights.iter().zip(frames) {
                add(*w, *frame);
            }
        } else {
            // A wrap or a tap straddling the first recorded sample.
            for (i, w) in weights.iter().enumerate() {
                add(*w, self.at(k.start + i));
            }
        }
        out
    }

    #[inline]
    fn read<const C: usize>(&self, tap: &DelayTap, extract: impl Fn(T) -> [f64; C]) -> [f64; C] {
        match tap {
            DelayTap::Near(k) => self.apply(k, extract),
            DelayTap::Causal(k) => self.apply(k, extract),
            DelayTap::Wide(k) => self.apply(k, extract),
        }
    }
}

impl Recorded<'_, [f64; 2]> {
    #[inline]
    pub fn stereo(&self, tap: &DelayTap) -> [f64; 2] {
        self.read(tap, |frame| frame)
    }
    #[inline]
    pub fn channel(&self, tap: &DelayTap, ch: usize) -> f64 {
        self.read(tap, |frame| [frame[ch]])[0]
    }
}

impl Recorded<'_, f64> {
    #[inline]
    pub fn mono(&self, tap: &DelayTap) -> f64 {
        self.read(tap, |sample| [sample])[0]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tuning<P> {
    Parameter(P),
    Sequence(usize),
}

/// Cache the two endpoint kernels of a crossfaded delay bank. Only
/// recompute when a new endpoint is accepted, even during a sweep.
#[derive(Debug, Clone)]
pub struct TapBank<const N: usize, const K: usize, Key = f64> {
    key: Option<(f64, f64, Tuning<Key>)>,
    taps: [[DelayTap; K]; N],
}

impl<const N: usize, const K: usize, Key> Default for TapBank<N, K, Key> {
    fn default() -> Self {
        Self {
            key: None,
            taps: [[DelayTap::default(); K]; N],
        }
    }
}
impl<const N: usize, const K: usize, Key: Copy + PartialEq> TapBank<N, K, Key> {
    #[inline]
    pub fn tune(
        &mut self,
        grid: &DelayGrid,
        param: Key,
        ages: impl FnOnce() -> [[usize; K]; N],
    ) -> &[[DelayTap; K]; N] {
        let key = Some((grid.rate, grid.lag, Tuning::Parameter(param)));
        if self.key != key {
            for (row, positions) in self.taps.iter_mut().zip(ages()) {
                for (tap, age) in row.iter_mut().zip(positions) {
                    *tap = grid.tap(age);
                }
            }
            self.key = key;
        }
        &self.taps
    }
}

impl<const K: usize> TapBank<1, K> {
    /// Reuse the integer part of the trajectory until the next crossing.
    #[inline]
    pub fn sequence(&mut self, grid: &DelayGrid, start: usize) -> &[DelayTap; K] {
        let taps = &mut self.taps[0];
        let previous = match self.key {
            Some((rate, lag, Tuning::Sequence(old))) if rate == grid.rate && lag == grid.lag => {
                Some(old)
            }
            _ => None,
        };
        // Retain the intersection of successive windows. A moving
        // pitch head can advance several design ticks on a single frame.
        let changed = match previous {
            Some(old) if start == old => return taps,
            Some(old) if start > old && start - old < K => {
                let count = start - old;
                taps.copy_within(count.., 0);
                K - count..K
            }
            Some(old) if start < old && old - start < K => {
                let count = old - start;
                taps.copy_within(..K - count, count);
                0..count
            }
            _ => 0..K,
        };
        for i in changed {
            taps[i] = grid.tap(start + i);
        }
        self.key = Some((grid.rate, grid.lag, Tuning::Sequence(start)));
        taps
    }
}

impl TapBank<1, 2> {
    /// Stationary endpoints move only at the start of a crossfade.
    #[inline]
    pub fn linear(
        &mut self,
        grid: &DelayGrid,
        index: usize,
        fraction: f64,
        at: impl Fn(usize) -> f64 + Copy,
    ) -> f64 {
        let [a, b] = if let Some(indices) = grid.exact_pair(index) {
            indices.map(at)
        } else {
            let [a, b] = self.sequence(grid, index);
            [a.read(at), b.read(at)]
        };
        a * (1. - fraction) + b * fraction
    }
}

/// Centered difference smoothed by four two-point averages. Its first
/// moment is 32 and its gain vanishes at both DC and Nyquist.
fn correct_moment(weights: &mut [f64], deficit: f64) {
    let shift = deficit / 32.;
    for (w, derivative) in weights.iter_mut().zip([-1., -4., -5., 0., 5., 4., 1.]) {
        *w += derivative * shift;
    }
}

impl<const N: usize> Weights<N> {
    #[inline(always)]
    fn paired<const M: usize>(&mut self, age: usize, gain: f64, grid: &Grid<M>) {
        self.accumulate(&grid.tap(age), gain);
    }

    #[inline(always)]
    fn accumulate<const M: usize>(&mut self, tap: &Kernel<M>, gain: f64) {
        let Kernel { start, weights } = *tap;
        if let Some(weights) = weights {
            for (slot, w) in self.values[start..start + M].iter_mut().zip(weights) {
                *slot += gain * w;
            }
            self.length = self.length.max(start + M);
        } else {
            self.values[start] += gain;
            self.length = self.length.max(start + 1);
        }
    }

    /// Project a causal impulse response. A direct sample stays direct,
    /// even when the design interval is shorter than one host frame.
    pub fn new(scale: f64, coeffs: impl IntoIterator<Item = f64>) -> Self {
        let basis = (44100. / 96000. ..1.)
            .contains(&scale)
            .then(|| AudioGrid::with_scale(scale * 96000., scale));
        Self::project(coeffs, basis.as_ref(), |i| {
            FractionalTap::new(i as f64 * scale)
        })
    }

    /// Reuse the fractional positions of a time-varying impulse response.
    /// A single held block uses the ordinary projection without a table.
    #[inline]
    pub fn fractional_curve<const K: usize>(
        scale: f64,
        segments: usize,
    ) -> impl Fn([f64; K]) -> Self {
        let taps = (segments > 1 && scale >= 1.)
            .then(|| std::array::from_fn::<_, K, _>(|i| FractionalTap::new(i as f64 * scale)));
        move |coeffs| match taps.as_ref() {
            Some(taps) => Self::project::<7>(coeffs, None, |i| taps[i]),
            None => Self::new(scale, coeffs),
        }
    }

    /// Preserve the exact response to DC and linear ramps. The
    /// detector must reject both and the summed windows must preserve
    /// their centers, including where interpolation orders overlap.
    pub(crate) fn with_moments(
        rate: f64,
        reference: f64,
        coeffs: impl IntoIterator<Item = f64> + Clone,
    ) -> Self {
        let mut out = Self::audio(rate, reference, coeffs.clone());
        let scale = rate / reference;
        if scale.fract() != 0. && out.length >= 7 {
            let mut gain = 0.;
            let mut target = 0.;
            for (age, w) in coeffs.into_iter().enumerate() {
                gain += w;
                target += w * age as f64;
            }
            let weights = &mut out.values[..out.length];
            let error = gain - weights.iter().sum::<f64>();
            weights[0] += error;
            let moment = weights
                .iter()
                .enumerate()
                .map(|(i, w)| i as f64 * w)
                .sum::<f64>();
            // The correction adds no taps to the realtime convolution.
            correct_moment(weights, target * scale - moment);
        }
        out
    }

    /// Evaluate a DC-rejecting kernel on differences for an exact
    /// null on constant input, even after rounding the weights.
    #[inline]
    pub(crate) fn differences(&self, current: f64, past: &[f64]) -> f64 {
        // Age zero contributes zero. Read the preceding values before
        // shifting the history to include the current input.
        self.values[1..self.length]
            .iter()
            .zip(past)
            .map(|(w, x)| w * (x - current))
            .sum()
    }

    /// The ages of short moving averages are fixed. During an edit only
    /// their levels change. Project the same ages once per span and keep
    /// the ordered products and sums of `audio` at every frame.
    #[inline]
    pub fn audio_curve<const K: usize>(
        rate: f64,
        reference: f64,
        frames: usize,
    ) -> impl FnMut([f64; K]) -> Self {
        enum Basis<const K: usize> {
            Short(Grid<7>, [Option<Kernel<7>>; K]),
            Long(Grid<17>, [Option<Kernel<17>>; K]),
            Direct,
        }

        fn grid<const M: usize>(rate: f64, scale: f64) -> Grid<M> {
            Grid::<M>::spaced(rate, scale, 19620. / (M / 2) as f64)
        }
        let scale = rate / reference;
        let mut basis = if frames < 4 || scale.fract() == 0. {
            Basis::Direct
        } else if rate <= 48000. {
            Basis::Long(grid(rate, scale), [None; K])
        } else if rate >= 64000. {
            Basis::Short(grid(rate, scale), [None; K])
        } else {
            // Preserve the overlap of two interpolation orders.
            Basis::Direct
        };
        move |coeffs| match &mut basis {
            Basis::Short(grid, taps) => Self::project_audio(grid, taps, coeffs),
            Basis::Long(grid, taps) => Self::project_audio(grid, taps, coeffs),
            Basis::Direct => Self::audio(rate, reference, coeffs),
        }
    }

    #[inline]
    fn project_audio<const M: usize, const K: usize>(
        grid: &Grid<M>,
        taps: &mut [Option<Kernel<M>>; K],
        coeffs: [f64; K],
    ) -> Self {
        let mut out = Self::default();
        for (age, (tap, level)) in taps.iter_mut().zip(coeffs).enumerate() {
            if level != 0. {
                out.accumulate(tap.get_or_insert_with(|| grid.tap(age)), level);
            }
        }
        out
    }

    /// A moving average needs the phases of the oldest tap and the
    /// *first* velocity right up to the top octave. Match both through
    /// 19.62 kHz. At 48 kHz there are eight positive frequency anchors.
    /// As the passband narrows, shorten the stencil to avoid amplifying
    /// ultrasonic input on the first, necessarily one-sided tap.
    pub fn audio(rate: f64, reference: f64, coeffs: impl IntoIterator<Item = f64> + Clone) -> Self {
        let scale = rate / reference;
        if scale.fract() == 0. {
            return Self::project::<7>(coeffs, None, |i| FractionalTap::new(i as f64 * scale));
        }
        // Overlap orders during tuning. No second filter runs on audio.
        let short = ((rate - 56000.) / 8000.).clamp(0., 1.);
        // A direct jump from 17 to nine taps exaggerates the velocity
        // error around 50 kHz when all four wear stages are active.
        let middle = ((56000. - rate) / 6000.).clamp(0., 1.);
        let long = ((50000. - rate) / 2000.).clamp(0., 1.);
        let mut out = Self::default();
        out.section::<7>(rate, scale, short, coeffs.clone());
        out.section::<9>(rate, scale, 1. - middle - short, coeffs.clone());
        out.section::<13>(rate, scale, middle - long, coeffs.clone());
        out.section::<17>(rate, scale, long, coeffs);
        out
    }
    fn section<const M: usize>(
        &mut self,
        rate: f64,
        scale: f64,
        blend: f64,
        coeffs: impl IntoIterator<Item = f64>,
    ) {
        if blend == 0. {
            return;
        }
        let basis = Grid::<M>::spaced(rate, scale, 19620. / (M / 2) as f64);
        for (age, level) in coeffs.into_iter().enumerate() {
            if level != 0. {
                self.paired(age, level * blend, &basis);
            }
        }
    }

    fn project<const M: usize>(
        coeffs: impl IntoIterator<Item = f64>,
        basis: Option<&Grid<M>>,
        tap_at: impl Fn(usize) -> FractionalTap,
    ) -> Self {
        let mut out = Self::default();
        for (i, gain) in coeffs.into_iter().enumerate() {
            if gain == 0. {
                continue;
            }
            if i == 0 {
                out.values[0] = gain;
            } else if let Some(grid) = basis {
                out.paired(i, gain, grid);
            } else {
                let tap = tap_at(i);
                out.length = tap.support().end;
                tap.add_to(&mut out.values, gain);
            }
        }
        while out.length > 1 && out.values[out.length - 1] == 0. {
            out.length -= 1;
        }
        out
    }
}

/// Record samples even when only a short prefix of the history is audible.
#[derive(Debug)]
pub struct Fir<const N: usize, const CHANNELS: usize = 2> {
    samples: [[f64; CHANNELS]; N],
    head: usize,
}

impl<const N: usize, const C: usize> Default for Fir<N, C> {
    fn default() -> Self {
        const { assert!(N.is_power_of_two()) }
        Self {
            samples: [[0.; C]; N],
            head: 0,
        }
    }
}

impl<const N: usize, const C: usize> Fir<N, C> {
    pub fn attenuate(&mut self, gain: f64) {
        for x in self.samples.iter_mut().flatten() {
            *x = crate::noise::flush_tiny(*x * gain);
        }
    }

    #[inline]
    pub(crate) fn push(&mut self, input: [f64; C]) {
        self.head = (self.head + N - 1) % N;
        self.samples[self.head] = input;
    }

    #[inline]
    pub fn process(&mut self, input: [f64; C], kernel: &Weights<N>) -> [f64; C] {
        self.push(input);
        let mut result = [0.; C];
        for (i, &w) in kernel.values[..kernel.length].iter().enumerate() {
            let frame = self.samples[(self.head + i) % N];
            for c in 0..C {
                result[c] += w * frame[c];
            }
        }
        result
    }

    /// Longer phase windows tolerate reassociation. Four independent
    /// partial sums remove the dependency chain through consecutive taps.
    #[inline]
    pub(crate) fn lanes(&mut self, input: [f64; C], kernel: &Weights<N>) -> [f64; C] {
        self.push(input);
        let mut sums = [[0.; C]; 4];
        let (chunks, tail) = kernel.values[..kernel.length].as_chunks::<4>();
        let mut index = self.head;
        for chunk in chunks {
            for i in 0..4 {
                let frame = self.samples[(index + i) % N];
                for c in 0..C {
                    sums[i][c] += chunk[i] * frame[c];
                }
            }
            index += 4;
        }
        for (i, w) in tail.iter().enumerate() {
            let frame = self.samples[(index + i) % N];
            for c in 0..C {
                sums[0][c] += w * frame[c];
            }
        }
        std::array::from_fn(|c| sums.iter().map(|s| s[c]).sum())
    }
}

impl<const N: usize> Fir<N> {
    /// Accumulate two adjacent outputs in the same tap order as two
    /// calls to process. The second read is the previous first read.
    #[inline]
    fn pair(
        &mut self,
        [first, second]: [[f64; 2]; 2],
        weights: impl Iterator<Item = [f64; 2]>,
    ) -> [[f64; 2]; 2] {
        self.push(first);
        let mut a = [0.; 2];
        let mut b = [0.; 2];
        let mut newer = second;
        for (i, [w, next]) in weights.enumerate() {
            let older = self.samples[(self.head + i) % N];
            for ch in 0..2 {
                a[ch] += w * older[ch];
                b[ch] += next * newer[ch];
            }
            newer = older;
        }
        self.push(second);
        [a, b]
    }

    #[inline]
    pub(crate) fn process_pair(
        &mut self,
        input: [[f64; 2]; 2],
        kernel: &Weights<N>,
    ) -> [[f64; 2]; 2] {
        self.pair(
            input,
            kernel.values[..kernel.length].iter().map(|&w| [w; 2]),
        )
    }
}

#[derive(Debug)]
/// Ramped FIR bank. EASE rounds the endpoints of isolated edits while
/// the default keeps the MCI midrange bank's linear transition.
pub struct Window<const N: usize, const EASE: bool = false> {
    history: Fir<N>,
    current: Weights<N>,
    target: Weights<N>,
    key: Option<[f64; 3]>,
    remaining: usize,
    ease: usize,
}

impl<const N: usize, const EASE: bool> Default for Window<N, EASE> {
    fn default() -> Self {
        Self {
            history: Fir::default(),
            current: Weights::default(),
            target: Weights::default(),
            key: None,
            remaining: 0,
            ease: 0,
        }
    }
}

impl<const N: usize, const EASE: bool> Window<N, EASE> {
    pub fn tune(
        &mut self,
        rate: f64,
        reference: f64,
        [a, b]: [f64; 2],
        length: usize,
        coefficient: impl FnMut(usize) -> f64,
    ) {
        let key = [rate, a, b];
        if self.key == Some(key) {
            return;
        }
        self.target = Weights::new(rate / reference, (0..length).map(coefficient));
        if self.key.replace(key).is_none() {
            self.current.clone_from(&self.target);
        } else {
            self.current.length = self.current.length.max(self.target.length);
            // Ease an isolated edit at both ends. A moving control
            // must keep travelling instead of restarting a slow attack
            // on every frame.
            let frames = ((rate * 0.002) as usize).max(1);
            self.ease = if EASE && self.remaining == 0 {
                frames
            } else {
                0
            };
            self.remaining = frames;
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.remaining == 1 {
            self.current.clone_from(&self.target);
            self.remaining = 0;
        } else if self.remaining > 1 {
            let step = self.step(self.remaining);
            for (v, &target) in self.current.values[..self.current.length]
                .iter_mut()
                .zip(&self.target.values)
            {
                *v += (target - *v) * step;
            }
            self.remaining -= 1;
        }
        self.history.process(input, &self.current)
    }

    #[inline]
    fn step(&self, remaining: usize) -> f64 {
        let left = remaining as f64;
        if EASE && self.ease > 0 {
            let span = self.ease as f64;
            // Ratios of remaining weights allow an in-place glide
            // without keeping another complete FIR around.
            1. - crate::math::smoothstep((left - 1.) / span) / crate::math::smoothstep(left / span)
        } else {
            left.recip()
        }
    }

    /// Evaluate adjacent samples with the two original coefficient steps.
    #[inline]
    pub fn process_pair(&mut self, input: [[f64; 2]; 2]) -> [[f64; 2]; 2] {
        if self.remaining == 0 {
            return self.history.process_pair(input, &self.current);
        }
        // A transition can change length on its final sample.
        if self.remaining <= 2 {
            return input.map(|x| self.process(x));
        }
        let first = self.step(self.remaining);
        let second = self.step(self.remaining - 1);
        self.remaining -= 2;
        let weights = self.current.values[..self.current.length]
            .iter_mut()
            .zip(&self.target.values)
            .map(|(v, &target)| {
                let a = *v + (target - *v) * first;
                *v = a + (target - a) * second;
                [a, *v]
            });
        self.history.pair(input, weights)
    }
}

/// At 96 kHz the MCI resonator averages the samples at 2i and 2i−1.
/// The last read at 192 kHz is at age 252 plus interpolation support.
pub type MidPeak = Window<256>;
impl MidPeak {
    pub fn peak(&mut self, rate: f64, frequency: f64, amount: f64) {
        // Introduce the last pair over the final 1/32 of a tap.
        let length = 1. + crate::stages::floor_depth(amount * 63.);
        let count = length.ceil() as usize;
        let mut paired = 0.;
        self.tune(rate, 96000., [frequency, amount], count * 2 - 1, |age| {
            if age == 0 {
                return (1.5 - amount).min(1.);
            }
            if age % 2 == 1 {
                let i = age.div_ceil(2);
                let phase = i as f64 * frequency;
                // At π/4 the upstream coefficient switches from
                // sin(π)=0 to cos(π/4). Join the two branches over
                // the last 1/127 of the approach to this phase.
                let wave = if phase < FRAC_PI_4 {
                    let sine = (phase * 4.).sin();
                    let to_cos = 1. - crate::ramp::engagement(1. - phase / FRAC_PI_4);
                    if to_cos > 0. {
                        sine + (phase.cos() - sine) * to_cos
                    } else {
                        sine
                    }
                } else {
                    phase.cos()
                };
                let window = ((length - i as f64) / length * FRAC_PI_2).sin();
                paired = wave * frequency * window * amount * 0.5;
            }
            paired
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn audio_curve_preserves_every_weight_and_the_last_tap() {
        fn compare<const N: usize, const K: usize>() {
            for rate in [
                44100., 44100.1, 47952.048, 48000., 48001., 53000., 60000., 64000., 88200., 96000.,
                192000.,
            ] {
                for frames in [1, 4, 32] {
                    let mut project = Weights::<N>::audio_curve::<K>(rate, 44100., frames);
                    for len in 0..=K {
                        let levels = std::array::from_fn(|j| {
                            if j >= len {
                                -0.
                            } else {
                                (j as f64 * 1.275).cos()
                            }
                        });
                        let expected = Weights::<N>::audio(rate, 44100., levels);
                        let actual = project(levels);
                        let fractional =
                            Weights::<N>::fractional_curve(rate / 44100., frames)(levels);
                        let direct = Weights::<N>::new(rate / 44100., levels);
                        assert_eq!(fractional.length, direct.length);
                        assert_eq!(
                            fractional.values.map(f64::to_bits),
                            direct.values.map(f64::to_bits)
                        );
                        assert_eq!(actual.length, expected.length);
                        assert_eq!(
                            actual.values.map(f64::to_bits),
                            expected.values.map(f64::to_bits)
                        );
                    }
                }
            }
        }
        compare::<64, 10>();
        compare::<128, 21>();
    }

    #[test]
    fn paired_eased_window_preserves_ramps_retargets_and_wraps() {
        for rate in [44100., 48000., 95999.5, 192000.] {
            let mut scalar = Window::<512, true>::default();
            let mut paired = Window::<512, true>::default();
            for (length, count) in [(5, 6), (100, 912), (14, 42), (82, 302), (3, 816)] {
                for window in [&mut paired, &mut scalar] {
                    window.tune(rate, 44100., [length as f64, 0.], length, |i| {
                        1. / (1. + i as f64)
                    });
                }
                for j in (0..count).step_by(2) {
                    let input = [j, j + 1]
                        .map(|i| [(f64::from(i) * 0.53).cos(), -(f64::from(i) * 0.71).sin()]);
                    let expected = input.map(|frame| scalar.process(frame).map(f64::to_bits));
                    assert_eq!(
                        paired
                            .process_pair(input)
                            .map(|frame| frame.map(f64::to_bits)),
                        expected
                    );
                }
            }
        }
    }

    #[test]
    fn paired_mid_peak_preserves_moving_weights_and_wraps() {
        for rate in [96000., 123456.5, 192000.] {
            let mut scalar = MidPeak::default();
            let mut paired = MidPeak::default();
            for (count, amount) in [(511, 1.), (7, 0.), (173, 0.75), (571, 0.2), (593, 1.)] {
                scalar.peak(rate, 0.43, amount);
                paired.peak(rate, 0.43, amount);
                let sample = |i| [(f64::from(i) * 0.3).sin(), (f64::from(i) * 0.71).cos()];
                assert_eq!(paired.process(sample(0)), scalar.process(sample(0)));
                for i in (1..count).step_by(2) {
                    let block = [sample(i), sample(i + 1)];
                    let expected = block.map(|x| scalar.process(x));
                    let actual = paired.process_pair(block);
                    assert_eq!(
                        actual.map(|x| x.map(f64::to_bits)),
                        expected.map(|x| x.map(f64::to_bits))
                    );
                }
            }
        }
    }

    #[test]
    fn recorded_reads_preserve_wrapped_and_partially_written_taps() {
        let mut stereo = crate::delay::Recording::<[f64; 2], 97>::default();
        let mut mono = crate::delay::Recording::<f64, 97>::default();
        for rate in [44100., 44100.1, 48000., 69999., 70000., 96000., 192000.] {
            let grid = DelayGrid::new(rate);
            stereo.reset();
            mono.reset();
            for i in 0..240 {
                if i == 111 {
                    stereo.reset();
                    mono.reset();
                }
                let x = if i % 4 == 0 {
                    -0.
                } else {
                    (f64::from(i) * 0.59).sin()
                };
                stereo.push([x, 0.5 - x]);
                mono.push(x);
                for delay in [0, 1, 7, 8, 12, 19] {
                    let tap = grid.tap(delay);
                    let frames = stereo.recorded();
                    let expected = tap.stereo(|age| stereo.at(age));
                    assert_eq!(
                        frames.stereo(&tap).map(f64::to_bits),
                        expected.map(f64::to_bits)
                    );
                    assert_eq!(
                        mono.recorded().mono(&tap).to_bits(),
                        tap.read(|age| mono.at(age)).to_bits()
                    );
                    for c in 0..2 {
                        assert_eq!(
                            frames.channel(&tap, c).to_bits(),
                            tap.read(|age| stereo.at(age)[c]).to_bits()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn moving_heads_reuse_only_their_own_adjacent_taps() {
        let mut bank = TapBank::<1, 4>::default();
        let mut grid = DelayGrid::default();
        let mut heads = TapBank::<1, 2>::default();
        for (rate, lag) in [
            (44100., 0),
            (48000., 0),
            (48000., 2),
            (88200., 2),
            (69999., 2),
            (70000., 2),
            (192000., 0),
        ] {
            grid = grid.with_lag(lag);
            let grid = grid.retune(rate);
            for start in [7, 8, 9, 7, 10, 8, 5, 2, 1, 0, 1, 7, 6] {
                assert_eq!(
                    bank.sequence(grid, start),
                    &std::array::from_fn(|i| grid.tap(start + i))
                );
                let at = |age: usize| (age * age) as f64;
                assert_eq!(
                    heads.linear(grid, start, 0.25, at),
                    grid.tap(start).read(at) * 0.75 + grid.tap(start + 1).read(at) * 0.25
                );
            }
            assert_eq!(bank.tune(grid, 6., || [[1; 4]])[0], [grid.tap(1); 4]);
            assert_eq!(bank.sequence(grid, 6)[0], grid.tap(6));
        }
    }

    #[test]
    fn native_delay_reads_preserve_dc_and_group_delay_up_to_the_last_tap() {
        let mut bank = TapBank::<1, 2>::default();
        for rate in [
            44100., 44101., 48000., 69999., 70000., 88199., 88200., 96000., 176400., 192000.,
        ] {
            let grid = DelayGrid::new(rate);
            for age in [0, 1, 4, 7, 8, 16, 23, 66, 147, 4510] {
                for (i, tap) in bank.sequence(&grid, age).iter().enumerate() {
                    let ideal = (age + i) as f64 * rate / 44100.;
                    let [dc, bias] = tap.stereo(|j| {
                        assert!(j < super::super::CAPACITY);
                        [1., j as f64 - ideal]
                    });
                    assert!(
                        (dc - 1.).abs() < 1e-10 && bias.abs() < 1e-9,
                        "{rate} Hz, age {ideal}, dc {dc}, delay error {bias}"
                    );
                }
            }
        }
    }
}
