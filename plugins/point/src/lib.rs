//! Point · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, delay::History, math, noise};

type Smoothed = airwindows_dsp::ramp::Continuous<
    State,
    3,
    { u64::MAX },
    airwindows_dsp::linked::dynamics::PointMotion,
>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Debug)]
struct Settings {
    trim: f64,
    fast: f64,
    slow: f64,
    amount: f64,
}

impl Settings {
    fn new(&[input, point, speed]: &[f32; 3]) -> Self {
        let trim = 10.0_f64.powf((f64::from(input) * 24.0 - 12.0) / 20.0);
        let fast = 1.0 / (f64::from(speed) + 0.2).powf(7.0);
        let amount = f64::from(point) * 2.0 - 1.0;
        let slow = if amount > 0.0 {
            fast / (1.001 - amount)
        } else {
            fast * (1.001 - (amount * 0.75).powf(2.0))
        };
        Self {
            trim,
            fast,
            slow,
            amount,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Envelope {
    fast: f64,
    slow: f64,
}

impl Envelope {
    fn shape(&mut self, sample: f64, settings: &Settings) -> f64 {
        let trimmed = sample * settings.trim;
        let level = trimmed.abs();
        self.fast = (self.fast + level / settings.fast) / (1.0 + 1.0 / settings.fast);
        if settings.amount == 0. {
            // Center is dry. Match both histories so the next move starts
            // from unity even after a long interval of expansion.
            self.slow = self.fast;
            return trimmed;
        }
        self.slow = (self.slow + level / settings.slow) / (1.0 + 1.0 / settings.slow);
        if self.slow == 0.0 {
            return 0.0;
        }
        // A cold detector can ask for 1,000x gain. Keep quiet attacks
        // and moderate expansion intact even when the trim is high.
        let gain = self.fast / self.slow;
        let expanded = trimmed * gain;
        if gain <= 2. || expanded.abs() <= 0.5 {
            return expanded;
        }
        // Round the corner where the two knees meet. Narrow the join
        // as gain rises so the output stays below max(1, 4 * level).
        // For m = max(0.5, 2 * level), m² >= level, so the limiter's
        // knee² / |expanded| term covers the extra 2 * (knee - m).
        let relative = 2. * level;
        let overlap = (1. - gain * (relative - 0.5).abs()).max(0.);
        let knee = relative.max(0.5) + overlap * overlap / (4. * gain);
        clip::soft_limit(expanded, knee)
    }
}

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    // At 192 kHz the oldest tap is ceil(2 * 192000 / 44100).
    history: History<[Envelope; 2], 9>,
    amount: f64,
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.noise = noise::Stereo::default();
        self.history.reset();
        self.amount = 0.;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        if self.amount != settings.amount && self.amount != 0. {
            // Undo retained expansion or compression in proportion to
            // the move toward center. A one-ULP miss otherwise exposes
            // the entire old ratio. Crossing center releases both lanes.
            let keep = (settings.amount / self.amount).clamp(0., 1.);
            if keep < 1. {
                self.history.for_each_mut(|pair| {
                    for detector in pair {
                        detector.slow = detector.fast + (detector.slow - detector.fast) * keep;
                    }
                });
            }
        }
        self.amount = settings.amount;

        // Each original detector updates every second frame. Retain the
        // physical interval and interpolate with nonnegative weights.
        // Tap zero is the preceding frame until we push the new pair.
        let lag = 2. * math::scale(rate) - 1.;
        let whole = lag as usize;
        let f = lag - whole as f64;
        let transparent = settings.amount == 0. && settings.trim == 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.high_gain_input(*l, *r);
            let mut pair = self.history.at(whole);
            if f > 0. {
                for (v, other) in pair.iter_mut().zip(self.history.at(whole + 1)) {
                    v.fast += (other.fast - v.fast) * f;
                    v.slow += (other.slow - v.slow) * f;
                }
            }
            let [a, b] = &mut pair;
            let frame = [a.shape(x, &settings), b.shape(y, &settings)];
            self.history.push(pair);
            if transparent {
                self.noise.advance();
            } else {
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Envelope, Settings, clip};

    #[test]
    fn quiet_attacks_keep_the_full_detector_ratio() {
        for point in [0.9, 0.95, 1.] {
            for speed in [0., 0.3, 0.5, 1.] {
                let settings = Settings::new(&[0.5, point, speed]);
                let gain = (1. + settings.slow) / (1. + settings.fast);
                for input in [0.0001, 0.05, -0.05] {
                    let output = Envelope::default().shape(input, &settings);
                    let expected = input * gain;
                    if expected.abs() <= 0.5 {
                        assert!((output - expected).abs() < 1e-14);
                    } else {
                        assert!((0.5..1.).contains(&output.abs()));
                    }
                }
            }
        }
    }

    #[test]
    fn expansion_joins_the_overload_guard_without_a_slope_jump() {
        for point in [0.75, 0.8, 0.9, 0.95, 1.] {
            let settings = Settings::new(&[0.5, point, 0.5]);
            let gain = (1. + settings.slow) / (1. + settings.fast);
            let shape = |level| Envelope::default().shape(level, &settings);
            let step = 1e-9;
            let half_width = 0.5 / gain;
            for x in [half_width, 0.25 - half_width, 0.25, 0.25 + half_width] {
                let before = (shape(x) - shape(x - step)) / step;
                let after = (shape(x + step) - shape(x)) / step;
                assert!((before - after).abs() < 1e-5 * gain, "{x} {before} {after}");
            }
            // Preserve the previous gain through 2x and never take more
            // off an attack than the old ratio-only limiter did.
            let guarded = clip::soft_limit(gain, 2.);
            let mut previous = 0.;
            for i in 1..=1024 {
                let x = f64::from(i) / 1024.;
                let y = shape(x);
                assert!(y >= previous && y <= (4. * x).max(1.));
                assert!(y >= x * guarded - 1e-14 && y <= x * gain + 1e-14);
                assert_eq!(shape(-x), -y);
                previous = y;
            }
        }
    }
}
