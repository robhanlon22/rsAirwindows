//! Cascaded averaging and point interpolation for FastDistance and Ultralight.

const STAGES: usize = 52;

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
    average: [f32; 2],
    history: [[f32; STAGES]; 2],
    initialized: usize,
    stages: crate::stages::Depth<STAGES>,
    skipped: usize,
}

impl Default for Distance {
    fn default() -> Self {
        Self {
            phase: 0.0,
            previous: [0.0; 2],
            current: [0.0; 2],
            average: [0.0; 2],
            history: [[0.0; STAGES]; 2],
            initialized: 0,
            stages: Default::default(),
            skipped: 0,
        }
    }
}

impl Distance {
    pub fn advance(&mut self, step: f32) -> bool {
        self.phase += step;
        if self.phase > 0.999_999_9 {
            self.phase = 0.0;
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

    fn active_history(&mut self, ch: usize, steps: usize, sample: f32) -> &mut [f32] {
        // Seed a returning stage just like a new stage, leaving the
        // histories of active and briefly bypassed stages alone.
        if steps > self.initialized {
            self.history[ch][self.initialized..steps].fill(sample);
        }
        &mut self.history[ch][..steps]
    }

    pub fn push(&mut self, input: [f64; 2], depth: &Depth) {
        self.select(depth.steps);
        self.previous = self.current;
        for (ch, dry) in input.into_iter().enumerate() {
            let average = (dry + f64::from(self.average[ch])) * 0.5;
            self.average[ch] = average as f32;
            let mut sample = f64::from(dry as f32 * (1.0 - depth.fraction))
                + average * f64::from(depth.fraction);
            for history in self
                .active_history(ch, depth.steps, sample as f32)
                .iter_mut()
                .rev()
            {
                sample = (sample + f64::from(*history)) * 0.5;
                *history = sample as f32;
            }
            self.current[ch] = sample as f32;
        }
        self.initialized = self.initialized.max(depth.steps);
    }

    // The float path rounds the fractional blend and every intermediate
    // average before feeding the next stage. midpoint also handles pairs
    // whose sum exceeds the float range.
    pub fn push_f32(&mut self, input: [f32; 2], depth: &Depth) {
        self.select(depth.steps);
        self.previous = self.current;
        for (ch, dry) in input.into_iter().enumerate() {
            self.average[ch] = dry.midpoint(self.average[ch]);
            let mut sample = dry * (1.0 - depth.fraction) + self.average[ch] * depth.fraction;
            for history in self
                .active_history(ch, depth.steps, sample)
                .iter_mut()
                .rev()
            {
                sample = sample.midpoint(*history);
                *history = sample;
            }
            self.current[ch] = sample;
        }
        self.initialized = self.initialized.max(depth.steps);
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
        // The inner stage was used one frame before it would expire.
        assert_eq!(filter.current, [0.5, -0.5]);
        filter.push([0.; 2], &both);
        assert_eq!(filter.current, [0.25, -0.25]);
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
        assert_eq!(filter.current, [1.0, -2.0]);

        // A newly activated second stage starts at the current input. Its
        // output then passes through the first stage, which retains history.
        filter.push_f32(
            [2.0, -4.0],
            &Depth {
                steps: 2,
                fraction: 0.0,
            },
        );
        assert_eq!(filter.current, [1.5, -3.0]);
        assert_eq!(Depth::new(1.0).steps, STAGES);
    }
}
