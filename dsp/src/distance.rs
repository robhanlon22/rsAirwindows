//! Cascaded averaging and point interpolation for FastDistance and Ultralight.

use crate::{Kernel, Precision, noise, resample};

/// The room's direct signal stays at host bandwidth. Reject peaks that
/// would overflow a float history before sending either branch to a filter.
#[derive(Debug, Default)]
pub struct Routing<const WET: usize, const VELOCITY: bool>;
impl<const N: usize, const WET: usize, const VELOCITY: bool> resample::Direct<N>
    for Routing<WET, VELOCITY>
{
    fn admit(input: [f64; 2]) -> [f64; 2] {
        input.map(noise::float_history_sample)
    }

    fn direct(input: [f64; 2], params: &[f32; N]) -> [f64; 2] {
        const {
            assert!(N > 0 && WET <= N);
        }
        if WET == N {
            return [0.; 2];
        }
        let gain = 1. - f64::from(params[WET]);
        let amount = if VELOCITY {
            (f64::from(params[N - 1]) * 8.).min(1.)
        } else {
            0.
        };
        input.map(|x| x * (gain * (1. - amount)))
    }
}

/// The room runs at 48 kHz, followed by the distance cascade on the host
/// grid. Pair each returning sample with its distance setting, including
/// during edits that are shorter than the conversion latency.
#[derive(Debug)]
pub struct RoomOutput<T, const N: usize, const WET: usize> {
    room: resample::Calibrated<T, N, Routing<WET, false>, 48000>,
    distance: Distance,
    controls: [f32; 256],
    index: usize,
    rate: f64,
}

impl<T: Default, const N: usize, const WET: usize> Default for RoomOutput<T, N, WET> {
    fn default() -> Self {
        Self {
            room: Default::default(),
            distance: Distance::default(),
            controls: [0.; 256],
            index: 0,
            rate: 0.,
        }
    }
}

impl<T: Kernel<N>, const N: usize, const WET: usize> Kernel<N> for RoomOutput<T, N, WET> {
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            room: crate::Kernel::prepared(c),
            distance: Distance::default(),
            controls: [0.; 256],
            index: 0,
            rate: 0.,
        }
    }
    fn reset(&mut self) {
        self.room.reset();
        self.distance = Distance::default();
        self.rate = 0.;
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.room.render(precision, rate, params, left, right);
        let delay = resample::latency::<48000>(rate) as usize;
        let pole = Pole::new(48000., rate);
        let target = params[N - 1];
        if rate != self.rate {
            self.controls.fill(target);
            self.index = 0;
            self.rate = rate;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let mut control = target;
            if delay > 0 {
                std::mem::swap(&mut self.controls[self.index], &mut control);
                self.index += 1;
                if self.index == delay {
                    self.index = 0;
                }
            }
            [*l, *r] = self
                .distance
                .process([*l, *r], &Depth::new(control), pole, rate);
        }
    }
}

/// H(z) = (1 + q (1-z^-1)) / (1 + p (1-z^-1)). In the design version
/// p=1 and q=0. Moving only its pole changes the air loss on every pass,
/// up to 53 times. Match the squared magnitude near DC and at a quarter
/// of the design rate. |1+p(1-z^-1)|² = 1 + 4p(p+1)sin²(πf/rate).
#[derive(Debug, Clone, Copy)]
pub struct Pole {
    amount: f64,
    lead: f64,
}
impl Pole {
    const ORIGINAL: Self = Self {
        amount: 0.5,
        lead: 0.,
    };
    pub fn new(reference: f64, rate: f64) -> Self {
        if reference == rate {
            return Self::ORIGINAL;
        }
        let ratio = rate / reference;
        let slope = 2. * ratio * ratio;
        let anchor = (std::f64::consts::FRAC_PI_4 / ratio).sin();
        let q = (slope - 1. / (anchor * anchor)) * 0.25;
        let p = q + slope;
        Self {
            amount: 2. / (1. + (1. + 4. * p).sqrt()),
            lead: 0.5 * ((1. + 4. * q).sqrt() - 1.),
        }
    }
}

const STAGES: usize = 52;
// The fractional stage must be the *next* pole of the same cascade.
const POLES: usize = STAGES + 1;

#[derive(Debug)]
pub struct Depth {
    steps: usize,
    fraction: f32,
}

impl Depth {
    pub fn new(control: f32) -> Self {
        let depth = f64::from(control * 7.28).powf(2.0) as f32;
        let steps = depth as usize;
        Self {
            steps,
            fraction: depth - steps as f32,
        }
    }
}

#[derive(Debug)]
pub struct Distance {
    phase: f32,
    previous: [f32; 2],
    current: [f32; 2],
    last_input: [f64; 2],
    history: [[f64; POLES]; 2],
    initialized: usize,
    stages: crate::stages::Depth<POLES>,
    skipped: usize,
    position: crate::ramp::Control,
}

impl Default for Distance {
    fn default() -> Self {
        Self {
            phase: 0.0,
            previous: [0.0; 2],
            current: [0.0; 2],
            last_input: [0.; 2],
            history: [[0.0; POLES]; 2],
            initialized: 0,
            stages: Default::default(),
            skipped: 0,
            position: Default::default(),
        }
    }
}

impl Distance {
    pub fn advance(&mut self, step: f32) -> bool {
        self.phase += step.clamp(0., 1.);
        if self.phase >= 1.0 {
            self.phase -= 1.;
            true
        } else {
            self.skipped += 1;
            false
        }
    }

    #[inline]
    fn select(&mut self, steps: usize) {
        let gap = std::mem::take(&mut self.skipped);
        // Stages are a prefix. Every stage past an expired one has
        // also been bypassed for at least as long.
        self.stages.advance_after_gap(steps, gap, 1, |i| {
            self.initialized = self.initialized.min(i);
        });
    }

    /// Slew large edits in pole units so crossing several stages in one
    /// host edit cannot replace the entire output in one sample.
    pub fn process(&mut self, input: [f64; 2], depth: &Depth, pole: Pole, rate: f64) -> [f64; 2] {
        let position = self.position.follow(
            depth.steps as f64 + f64::from(depth.fraction),
            (rate * 0.002) as usize,
        );
        let depth = Depth {
            steps: position as usize,
            fraction: position.fract() as f32,
        };
        self.filter(input, &depth, pole)
    }

    /// Blend the outputs of adjacent prefixes. Crossing an integer now keeps
    /// the same history, even when the next edit reverses the move.
    pub fn filter(&mut self, input: [f64; 2], depth: &Depth, pole: Pole) -> [f64; 2] {
        let count = depth.steps + usize::from(depth.fraction > 0.);
        self.select(count);
        // Keep recently demoted stages following the signal until they
        // expire. Otherwise reversing a sweep can play an old waveform.
        let live = self.initialized.max(count).min(self.stages.recent_end());
        let output = std::array::from_fn(|ch| {
            let mut last = std::mem::replace(&mut self.last_input[ch], input[ch]);
            let mut sample = input[ch];
            let mut selected = sample;
            for (i, memory) in self.history[ch][..live].iter_mut().enumerate() {
                let previous = sample;
                if i < self.initialized {
                    let corrected = previous + pole.lead * (previous - last);
                    sample = corrected * pole.amount + *memory * (1. - pole.amount);
                    last = *memory;
                }
                // The original halves converge exactly in float. On the
                // finer grid rounding every step can leave all 53 stages
                // a few ulps short of a constant input, even after silence.
                *memory = if pole.lead == 0. {
                    f64::from(sample as f32)
                } else {
                    sample
                };
                if i < depth.steps {
                    selected = sample;
                } else if i == depth.steps {
                    selected = previous + (sample - previous) * f64::from(depth.fraction);
                }
            }
            selected
        });
        self.initialized = live;
        output
    }

    pub fn push(&mut self, input: [f64; 2], depth: &Depth) {
        self.previous = self.current;
        self.current = self.filter(input, depth, Pole::ORIGINAL).map(|x| x as f32);
    }

    pub fn push_f32(&mut self, input: [f32; 2], depth: &Depth) {
        self.push(input.map(f64::from), depth);
    }

    pub fn frame(&self) -> [f64; 2] {
        std::array::from_fn(|ch| {
            let previous = self.previous[ch];
            let current = self.current[ch];
            let difference = current - previous;
            if difference.is_finite() {
                f64::from(previous + difference * self.phase)
            } else {
                // Opposite peaks can overflow the difference even at phase
                // zero. Weight those endpoints before adding them instead.
                f64::from(previous * (1.0 - self.phase) + current * self.phase)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_settings_share_the_same_pole_at_every_boundary() {
        for n in 1..=STAGES {
            for rate in [44100., 96000., 192000.] {
                let mut a = Distance::default();
                let mut b = Distance::default();
                let below = Depth {
                    steps: n - 1,
                    fraction: 1.0_f32.next_down(),
                };
                let above = Depth {
                    steps: n,
                    fraction: f32::EPSILON,
                };
                let amount = Pole::new(44100., rate);
                for t in 0..96 {
                    let x = [0.25 * (f64::from(t) / 8.).sin(); 2];
                    let left = a.filter(x, &below, amount);
                    let right = b.filter(x, if t % 2 == 0 { &below } else { &above }, amount);
                    assert!((left[0] - right[0]).abs() < 1e-6, "{n} poles at {rate}");
                }
            }
        }
    }

    #[test]
    fn reversing_coarse_moves_never_recalls_an_old_waveform() {
        let mut distance = Distance::default();
        let mut previous = 0.;
        for i in 0..8192 {
            let x = (f64::from(i) * std::f64::consts::TAU / 320.).sin() * 0.25;
            let n = i / 32 % 64;
            let depth = Depth::new(n.min(64 - n) as f32 / 32.);
            let frame = distance.process([x; 2], &depth, Pole::new(44100., 48000.), 48000.);
            assert!((frame[0] - previous).abs() < 0.01);
            previous = frame[0];
        }
    }

    #[test]
    fn full_scale_float_pairs_do_not_poison_the_averages() {
        let mut filter = Distance::default();
        let peaks = [f32::MAX, -f32::MAX];
        let dry = Depth::new(0.0);
        filter.push_f32(peaks, &dry);
        filter.push_f32(peaks, &dry);
        assert_eq!(filter.frame(), peaks.map(f64::from));

        let cascade = Depth {
            steps: STAGES,
            fraction: 0.0,
        };
        filter.push_f32(peaks, &cascade);
        assert_eq!(filter.current, peaks);
    }

    #[test]
    fn opposite_peaks_interpolate_through_zero() {
        let mut filter = Distance::default();
        let peak = f64::from(f32::MAX);
        let dry = Depth::new(0.0);
        filter.push([peak, -peak], &dry);
        filter.push([-peak, peak], &dry);
        assert_eq!(filter.frame(), [peak, -peak]);
        assert!(!filter.advance(0.5));
        assert_eq!(filter.frame(), [0.0; 2]);
    }

    #[test]
    fn a_shallow_visit_cannot_extend_a_deeper_stages_lifetime() {
        let mut filter = Distance::default();
        let both = Depth {
            steps: 2,
            fraction: 0.,
        };
        let first = Depth {
            steps: 1,
            fraction: 0.,
        };
        let off = Depth::new(0.);
        filter.push([1., -1.], &both);
        for _ in 0..2047 {
            filter.push([0.; 2], &off);
        }
        filter.push([0.; 2], &first);
        // Even a stage one frame short of expiry follows the input.
        assert_eq!(filter.current, [0.; 2]);
        filter.push([0.25; 2], &both);
        assert_eq!(filter.current, [0.125; 2]);
    }

    #[test]
    fn skipped_frames_count_toward_the_next_internal_update() {
        let mut filter = Distance::default();
        let on = Depth {
            steps: 1,
            fraction: 0.,
        };
        filter.push([1., -1.], &on);
        for _ in 0..2047 {
            filter.push([0.; 2], &Depth::new(0.));
        }
        assert!(!filter.advance(0.5));
        assert!(filter.advance(0.5));
        filter.push_f32([0.125, -0.25], &on);
        // A fresh stage starts at the incoming level, including after a
        // precision change. Starting it at zero would halve the first sample.
        assert_eq!(filter.current, [0.125, -0.25]);
    }

    #[test]
    fn changing_distance_preserves_previously_active_stages() {
        let mut filter = Distance::default();
        let first = Depth {
            steps: 1,
            fraction: 0.0,
        };
        filter.push([2.0, -4.0], &first);
        filter.push([0.0; 2], &Depth::new(0.0));
        filter.push([0.0; 2], &first);
        assert_eq!(filter.current, [0.5, -1.0]);

        // A newly activated second stage starts at the output of the
        // first stage, which retains history.
        filter.push_f32(
            [2.0, -4.0],
            &Depth {
                steps: 2,
                fraction: 0.0,
            },
        );
        assert_eq!(filter.current, [1.25, -2.5]);
        assert_eq!(Depth::new(1.0).steps, STAGES);
    }
}
