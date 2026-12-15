//! Direct form II transposed. Coefficients are shared by the two lanes, while
//! the two integrators belong to each channel and persist across host blocks.

// The original four filter types are one-based with a small offset
// before rounding up. Preserve the exact boundaries for host and DSP.
pub(crate) fn filter_type(x: f64) -> f64 {
    (x * 3.999 + 1e-05).ceil()
}

pub(crate) fn frequency(x: f64) -> f64 {
    x * x * x * 0.9999 + 0.0001
}

pub(crate) fn resonance(x: f64) -> f64 {
    x * x * x * 29.99 + 0.01
}

#[derive(Debug, Default)]
pub(crate) struct Stereo {
    pub freq: f64,
    pub reso: f64,
    pub a0: f64,
    pub a1: f64,
    pub a2: f64,
    pub b1: f64,
    pub b2: f64,
    pub s_l1: f64,
    pub s_l2: f64,
    pub s_r1: f64,
    pub s_r2: f64,
}

impl Stereo {
    pub(crate) fn tune_bandpass(&mut self, frequency: f64, resonance: f64) {
        self.freq = frequency;
        self.reso = resonance;
        let k = (std::f64::consts::PI * self.freq).tan();
        let norm = 1.0 / (1.0 + k / self.reso + k * k);
        self.a0 = k / self.reso * norm;
        self.a1 = 0.0;
        self.a2 = -self.a0;
        self.b1 = 2.0 * (k * k - 1.0) * norm;
        self.b2 = (1.0 - k / self.reso + k * k) * norm;
    }

    pub(crate) fn tune_lowpass(&mut self) {
        let k = (std::f64::consts::PI * self.freq).tan();
        let norm = 1.0 / (1.0 + k / self.reso + k * k);
        self.a0 = k * k * norm;
        self.a1 = 2.0 * self.a0;
        self.a2 = self.a0;
        self.b1 = 2.0 * (k * k - 1.0) * norm;
        self.b2 = (1.0 - k / self.reso + k * k) * norm;
    }

    #[inline]
    pub(crate) fn left(&mut self, x: f64) -> f64 {
        let y = x * self.a0 + self.s_l1;
        self.s_l1 = x * self.a1 - y * self.b1 + self.s_l2;
        self.s_l2 = x * self.a2 - y * self.b2;
        y
    }

    #[inline]
    pub(crate) fn right(&mut self, x: f64) -> f64 {
        let y = x * self.a0 + self.s_r1;
        self.s_r1 = x * self.a1 - y * self.b1 + self.s_r2;
        self.s_r2 = x * self.a2 - y * self.b2;
        y
    }
}

/// Retune the seven low-pass sections in Dirt and Edge. Keep steady
/// coefficients and their filter state untouched across block boundaries.
pub(crate) fn retune_drive(filters: &mut [Stereo; 7], cutoff: f64) {
    if filters[0].freq == cutoff {
        return;
    }
    for (filter, q) in filters.iter_mut().zip(crate::filters::limits::SEVEN) {
        bound_pair::<4>(&mut filter.s_l1, &mut filter.s_l2);
        bound_pair::<4>(&mut filter.s_r1, &mut filter.s_r2);
        filter.freq = cutoff;
        filter.reso = q;
        filter.tune_lowpass();
    }
    // Only the last section feeds the output directly.
    let stage = &mut filters[6];
    bound_retune::<4, 4>(
        stage.b1,
        stage.b2,
        [
            (&mut stage.s_l1, &mut stage.s_l2),
            (&mut stage.s_r1, &mut stage.s_r2),
        ],
    );
}

/// When the new poles approach DC or Nyquist, a mismatch between the
/// previous integrators can ring for hundreds of samples even if both are
/// small. Scale the pair together, only when coefficients change.
pub(crate) fn bound_retune<const LIMIT: u16, const TARGET: u16>(
    b1: f64,
    b2: f64,
    channels: [(&mut f64, &mut f64); 2],
) {
    let pole_distance = (1.0 - b1.abs() + b2).sqrt();
    let headroom = f64::from(LIMIT) * pole_distance;
    for (first, second) in channels {
        let mismatch = (*first - b1.signum() * *second).abs();
        if mismatch > headroom {
            let gain = f64::from(TARGET) * pole_distance / mismatch;
            *first *= gain;
            *second *= gain;
        }
    }
}

// Switching coefficients can pump energy into a transposed filter, even
// when both fixed filters are stable. Preserve the relative phase of the
// two integrators. Leave ordinary signal paths and their rounding untouched.
#[inline]
fn bound_pair<const LIMIT: u16>(first: &mut f64, second: &mut f64) {
    let headroom = f64::from(LIMIT);
    if first.abs() > headroom || second.abs() > headroom {
        let gain = headroom / first.abs().max(second.abs());
        *first *= gain;
        *second *= gain;
    }
}

#[inline]
// The seven-stage resonant Isolator and three-stage Console boosts need
// more internal headroom than the single filters and feedback paths.
pub(crate) fn bound_history<const LIMIT: u16>(bank: &mut [f64], first: usize) {
    let (head, tail) = bank.split_at_mut(first + 1);
    bound_pair::<LIMIT>(&mut head[first], &mut tail[0]);
}
