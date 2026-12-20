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
        // A cold slow detector at full Point can ask for 1,000x gain.
        // Round only the expansion above 2x, leaving the trim independent.
        trimmed * clip::soft_limit(self.fast / self.slow, 2.0)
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
