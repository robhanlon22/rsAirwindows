//! Interleaved clipper phases on a fixed physical interval.
//! Visit p phases at q substeps per host frame. A given phase
//! therefore sees p/q host frames between calls, near one 44.1 kHz tick.
//! The last substep always receives the original host sample exactly.
pub const PHASES: usize = 75;
pub const STEPS: usize = 17;
const TAPS: usize = 16;

pub fn spacing<const LIMIT: usize>(rate: f64, steps: usize, tolerance: f64) -> (usize, usize) {
    const { assert!(LIMIT >= 5 && LIMIT <= PHASES) }
    let ratio = rate.clamp(44100., 192000.) / 44100.;
    let mut best = (1, 1);
    let mut error = f64::MAX;
    for q in 1..=steps {
        let p = (ratio * q as f64).round() as usize;
        if p > LIMIT {
            break;
        }
        let delta = (p as f64 / q as f64 - ratio).abs();
        if delta < error {
            best = (p, q);
            error = delta;
        }
        if delta < tolerance * ratio {
            break;
        }
    }
    best
}

type Frame = [f64; 2];

/// A centered window needs future samples. The single-stage clippers
/// have no spare lookahead, so interpolate only their intermediate events
/// using a causal fit. Each coefficient row is prepared on a rate change.
#[derive(Debug, Default)]
pub struct Clock<const LIMIT: usize = PHASES> {
    rate: f64,
    phases: usize,
    steps: usize,
    history: [Frame; TAPS],
    coefficients: [[f64; STEPS - 1]; TAPS],
    started: bool,
}

impl<const LIMIT: usize> Clock<LIMIT> {
    /// Clear the interpolation history. The factorization depends on the
    /// host rate alone, so a stop and restart need no new design.
    pub fn reset(&mut self) {
        self.history.fill([0.; 2]);
        self.started = false;
    }

    pub fn prepare(&mut self, rate: f64) -> bool {
        if rate == self.rate {
            return false;
        }
        let (phases, steps) = spacing::<LIMIT>(rate, STEPS, 0.001);
        self.reset();
        self.rate = rate;
        self.phases = phases;
        self.steps = steps;
        if steps > 1 {
            self.design();
        }
        true
    }

    #[cold]
    fn design(&mut self) {
        // Least-squares fractional delay over 0..20 kHz. The normal
        // matrix is sinc(i-j), plus a small energy penalty to bound
        // out-of-band gain. Factor it once for all requested phases.
        let w = std::f64::consts::TAU * 20000. / self.rate;
        let sinc = |n: f64| if n == 0. { 1. } else { (n * w).sin() / (n * w) };
        let row: [f64; TAPS] = std::array::from_fn(|i| sinc(i as f64));
        let mut a = [[0.; TAPS]; TAPS];
        for i in 0..TAPS {
            for j in 0..=i {
                let mut x = row[i - j];
                for (&u, &v) in a[i][..j].iter().zip(&a[j]) {
                    x -= u * v;
                }
                a[i][j] = if i == j {
                    (x + 0.0001).sqrt()
                } else {
                    x / a[j][j]
                };
            }
        }
        for k in 0..self.steps - 1 {
            let mut b = [0.; TAPS];
            let age = 1. - (k + 1) as f64 / self.steps as f64;
            for i in 0..TAPS {
                let mut x = sinc(i as f64 - age);
                for j in 0..i {
                    x -= a[i][j] * b[j];
                }
                b[i] = x / a[i][i];
            }
            for i in (0..TAPS).rev() {
                let mut x = b[i];
                for j in i + 1..TAPS {
                    x -= a[j][i] * b[j];
                }
                b[i] = x / a[i][i];
            }
            // Unit gain at DC with the smallest squared change to the
            // fit. Putting the whole error on the newest tap biases
            // the intersample peaks used by the clipping detector.
            let correction = (1. - b.iter().sum::<f64>()) / TAPS as f64;
            for (row, tap) in self.coefficients.iter_mut().zip(b) {
                row[k] = tap + correction;
            }
        }
    }

    pub fn steps(&self) -> usize {
        self.steps
    }
    pub fn phases(&self) -> usize {
        self.phases
    }

    /// Select the substep whose previous input was an exact host frame.
    pub fn receive(&self) -> usize {
        (self.phases - 1) % self.steps
    }

    /// A nearly integral period can round down to an integral number of
    /// host frames. Keep the original ceil-based latency in that case.
    pub fn pad(&self) -> bool {
        self.phases.div_ceil(self.steps) < super::lookahead_latency(self.rate) as usize
    }

    // Every input age supplies all intersample phases. Keep each
    // phase sum in the original newest-to-oldest order.
    #[inline]
    fn project<const N: usize>(&self, visits: &mut [Frame]) {
        let mut sum = [[0.; 2]; N];
        let mut bounds = [0_f64; 2];
        for (x, row) in self.history.iter().zip(&self.coefficients) {
            for ch in 0..2 {
                bounds[ch] = bounds[ch].max(x[ch].abs());
            }
            for i in 0..N {
                sum[i][0] += x[0] * row[i];
                sum[i][1] += x[1] * row[i];
            }
        }
        for (out, value) in visits.iter_mut().zip(sum) {
            *out = std::array::from_fn(|i| value[i].clamp(-bounds[i], bounds[i]));
        }
    }

    #[inline]
    pub fn samples<'a>(&mut self, input: Frame, buffer: &'a mut [Frame; STEPS]) -> &'a [Frame] {
        let (last, visits) = buffer[..self.steps]
            .split_last_mut()
            .expect("a configured clock always visits the host sample");
        *last = input;
        if self.steps > 1 {
            self.history.copy_within(..TAPS - 1, 1);
            self.history[0] = input;
            if self.started {
                match visits.len() {
                    1 => self.project::<1>(visits),
                    2 => self.project::<2>(visits),
                    3..=5 => self.project::<5>(visits),
                    6..=10 => self.project::<10>(visits),
                    _ => self.project::<{ STEPS - 1 }>(visits),
                }
            } else {
                visits.fill([0.; 2]);
                self.started = true;
            }
        }
        &buffer[..self.steps]
    }
}

#[test]
fn restarting_reuses_the_fit_without_replaying_the_old_input() {
    fn check<const LIMIT: usize>() {
        let mut clock = Clock::<LIMIT>::default();
        for rate in [192000., 44100., 47952.048, 96000., 192000.] {
            let mut fresh = Clock::<LIMIT>::default();
            fresh.prepare(rate);
            clock.prepare(rate);
            let (mut a, mut b) = ([[0.; 2]; STEPS], [[0.; 2]; STEPS]);
            for _ in 0..TAPS {
                clock.samples([0.7, -0.8], &mut a);
            }
            clock.reset();
            assert!(!clock.prepare(rate));
            for i in 0..2 * TAPS {
                let input = [(i as f64 * 0.19).cos(), -0.2];
                assert_eq!(clock.samples(input, &mut a), fresh.samples(input, &mut b));
            }
        }
    }
    check::<13>();
    check::<PHASES>();
}

#[test]
fn intersample_sums_keep_the_exact_tap_order_and_signs() {
    for steps in 2..=STEPS {
        let mut clock = Clock::<PHASES> {
            steps,
            started: true,
            ..Default::default()
        };
        for (i, row) in clock.coefficients.iter_mut().enumerate() {
            for (phase, gain) in row.iter_mut().enumerate() {
                *gain = ((i * STEPS + phase) as f64 * 0.73).cos();
            }
        }
        for j in 0..TAPS * 2 {
            let input = if j % 6 == 0 {
                [-0., 0.]
            } else {
                [(j as f64 * 0.017).cos(), (j as f64 * 2.231).sin()]
            };
            let mut buffer = [[0.; 2]; STEPS];
            let samples = clock.samples(input, &mut buffer);
            assert_eq!(
                samples[steps - 1].map(f64::to_bits),
                input.map(f64::to_bits)
            );
            for (phase, value) in samples[..steps - 1].iter().enumerate() {
                for ch in 0..2 {
                    let mut sum = 0.;
                    let mut bound = 0_f64;
                    for (x, weights) in clock.history.iter().zip(&clock.coefficients) {
                        sum += weights[phase] * x[ch];
                        bound = bound.max(x[ch].abs());
                    }
                    assert_eq!(value[ch].to_bits(), sum.clamp(-bound, bound).to_bits());
                }
            }
        }
    }
}
