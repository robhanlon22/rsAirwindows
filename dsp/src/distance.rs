//! Cascaded averaging and point interpolation for FastDistance and Ultralight.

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
    history: [[f32; POLES]; 2],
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

    /// Preserve each pole's time constant when processing at the host rate.
    pub fn coefficient(reference: f64, rate: f64) -> f64 {
        1. - 0.5_f64.powf(reference.min(rate) / rate)
    }

    /// Slew large edits in pole units so crossing several stages in one
    /// host edit cannot replace the entire output in one sample.
    pub fn process(&mut self, input: [f64; 2], depth: &Depth, amount: f64, rate: f64) -> [f64; 2] {
        let position = self.position.follow(
            depth.steps as f64 + f64::from(depth.fraction),
            (rate * 0.002) as usize,
        );
        let depth = Depth {
            steps: position as usize,
            fraction: position.fract() as f32,
        };
        self.filter(input, &depth, amount)
    }

    /// Blend the outputs of adjacent prefixes. Crossing an integer now keeps
    /// the same history, even when the next edit reverses the move.
    pub fn filter(&mut self, input: [f64; 2], depth: &Depth, amount: f64) -> [f64; 2] {
        let count = depth.steps + usize::from(depth.fraction > 0.);
        self.select(count);
        // Keep recently demoted stages following the signal until they
        // expire. Otherwise reversing a sweep can play an old waveform.
        let live = self.initialized.max(count).min(self.stages.recent_end());
        let output = std::array::from_fn(|ch| {
            let mut sample = input[ch];
            let mut selected = sample;
            for (i, memory) in self.history[ch][..live].iter_mut().enumerate() {
                let previous = sample;
                if i < self.initialized {
                    sample = previous * amount + f64::from(*memory) * (1. - amount);
                }
                *memory = sample as f32;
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
        self.current = self.filter(input, depth, 0.5).map(|x| x as f32);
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
                let amount = Distance::coefficient(44100., rate);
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
            let frame = distance.process([x; 2], &depth, 0.5, 48000.);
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
