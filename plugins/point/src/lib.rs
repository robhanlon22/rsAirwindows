//! Point · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3, 0b001>, metadata::METADATA);

#[derive(Debug)]
struct Settings {
    trim: f64,
    fast: f64,
    slow: f64,
    neutral: bool,
}

impl Settings {
    fn new(&[input, point, speed]: &[f32; 3], rate: f64) -> Self {
        let trim = 10.0_f64.powf((f64::from(input) * 24.0 - 12.0) / 20.0);
        let fast = 1.0 / (f64::from(speed) + 0.2).powf(7.0);
        let amount = f64::from(point) * 2.0 - 1.0;
        let slow = if amount > 0.0 {
            fast / (1.001 - amount)
        } else {
            fast * (1.001 - (amount * 0.75).powf(2.0))
        };
        // The divisors are old-to-new ratios, so reducing them
        // speeds the envelopes up. Map the pole, including fast
        // settings where the divisor is less than one.
        let duration = |divisor: f64| {
            if rate == 44100. {
                divisor
            } else {
                1. / airwindows_dsp::linked::pole_rate(1. / (1. + divisor), math::scale(rate)) - 1.
            }
        };
        Self {
            trim,
            fast: duration(fast),
            slow: duration(slow),
            neutral: point == 0.5,
        }
    }
}

#[derive(Debug, Default)]
struct Envelope {
    fast: f64,
    slow: f64,
}

impl Envelope {
    fn shape(&mut self, sample: f64, settings: &Settings) -> f64 {
        let trimmed = sample * settings.trim;
        let level = trimmed.abs();
        self.fast = (self.fast + level / settings.fast) / (1.0 + 1.0 / settings.fast);
        if settings.neutral {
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
    lanes: [[Envelope; 2]; 2],
    lane: usize,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params, rate);
        // With just one frame at center the other lane won't run,
        // so release its ratio here too.
        if settings.neutral && left.len() == 1 {
            for detector in &mut self.lanes[self.lane ^ 1] {
                detector.slow = detector.fast;
            }
        }
        let transparent = settings.neutral && settings.trim == 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            let [a, b] = &mut self.lanes[self.lane];
            self.lane ^= 1;
            let frame = [a.shape(x, &settings), b.shape(y, &settings)];
            if transparent {
                self.noise.advance();
            } else {
                [*l, *r] = self.noise.output(frame, precision);
            }
        }
    }
}
