//! ZAcidLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::drive, math, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Serial<State, 6, 44100>, 6>,
    metadata::METADATA
);

#[derive(Debug, Clone, Copy)]
struct Settings {
    cutoff: f64,
    over: f64,
    under: f64,
    meltdown: f64,
    drive: f64,
    output: f64,
}

impl Settings {
    fn new(params: &[f32; 6], scale: f64) -> Self {
        let [cutoff, over, under, meltdown, input, output] = params.map(f64::from);
        let mut cutoff = cutoff.powf(3.0) / scale;
        cutoff /= 2.0 / scale.powf(0.5 - (scale - 1.0) * 0.0375);
        Self {
            cutoff: cutoff.clamp(0.0001, 1.0),
            over,
            under,
            meltdown,
            drive: drive::input_gain(input),
            output,
        }
    }

    fn trim(self) -> f64 {
        let half = self.cutoff * 0.5;
        1.0 - half.powf(1.0 / half)
    }
}

#[derive(Debug, Default)]
struct Curve {
    points: [f64; 4],
    sum: f64,
    pending: f64,
}

impl Curve {
    fn sample(
        &mut self,
        input: f64,
        settings: Settings,
        phase: f64,
        trim: f64,
        event: Option<f64>,
    ) -> f64 {
        let contribution = input * settings.cutoff;
        let point = |sum: f64| sum * (1. - settings.meltdown) + input * settings.meltdown;
        // A wrap inside the preceding frame straddled two possible
        // endpoints. Finish the later one now that its sample is known.
        if self.pending > 0. {
            let later = point(self.sum + contribution);
            self.points[0] += self.pending * (later - self.points[0]);
            self.sum = contribution * (1. - self.pending);
            self.pending = 0.;
        } else {
            self.sum += contribution;
        }
        let t = phase * trim;
        let low = if let Some(weight) = event {
            // At integral periods weight is exactly one, retaining the
            // original cubic and detector update bit for bit.
            let prior = if weight < 1. {
                self.interpolate(trim)
            } else {
                0.
            };
            let next = point(self.sum);
            self.pending = 1. - weight;
            if self.pending == 0. {
                self.sum = 0.;
            }
            let [a, b, c, _] = self.points;
            self.points = [next, a, b, c];
            self.interpolate(t) * weight + prior * self.pending
        } else {
            self.interpolate(t)
        };
        (low * settings.under + (input - low) * settings.over) * settings.drive
    }

    fn interpolate(&self, t: f64) -> f64 {
        let [a, b, c, d] = self.points;
        let inverse = 1.0 - t;
        d * inverse.powf(3.0)
            + c * 3.0 * inverse.powf(2.0) * t
            + b * 3.0 * inverse * t * t
            + a * t.powf(3.0)
    }
}

#[derive(Debug)]
struct Split {
    phase: f64,
    curves: [Curve; 2],
}

impl Default for Split {
    fn default() -> Self {
        Self {
            phase: 1.0,
            curves: Default::default(),
        }
    }
}

impl Split {
    fn process(&mut self, input: [f64; 2], settings: Settings, trim: f64) -> [f64; 2] {
        self.phase += settings.cutoff;
        let event = if self.phase > 1. {
            self.phase -= 1.;
            // The two endpoint choices join over 1/32 of a design
            // sample. Crossfading a full sample smooths away the
            // characteristic high-frequency return of this filter.
            Some(math::smoothstep(self.phase * 32. / settings.cutoff))
        } else {
            None
        };
        std::array::from_fn(|ch| {
            self.curves[ch].sample(input[ch], settings, self.phase, trim, event)
        })
    }
}

#[derive(Debug, Default)]
struct State {
    split: Split,
    output: drive::OutputStage,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params, math::scale(rate));
        let trim = settings.trim();
        let tuning = self.output.prepare(rate, (15500.0, 0.935), 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let driven = self.split.process(input, settings, trim);
            let shaped = self.output.process(driven, &tuning, drive::quintic);
            [*l, *r] = self
                .noise
                .output(shaped.map(|x| x * settings.output), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_wrap_shares_the_last_sample_once() {
        let mut split = Split {
            phase: 0.5 + 0.5 / 64.,
            ..Default::default()
        };
        let settings = Settings::new(&[1., 0., 1., 0., 0.1, 1.], 1.);
        // At the midpoint of the join, half the second sample belongs
        // in the stored point and half starts the next integration.
        split.process([1., 0.], settings, settings.trim());
        split.process([2., 0.], settings, settings.trim());
        assert_eq!(split.curves[0].points, [1., 0., 0., 0.]);
        assert_eq!(split.curves[0].sum, 0.5);
        assert_eq!(split.curves[1].points, [0.; 4]);
    }

    #[test]
    fn cycle_accumulates_through_one_and_carries_the_remainder() {
        let mut split = Split::default();
        let settings = Settings {
            cutoff: 0.5,
            over: 0.0,
            under: 1.0,
            meltdown: 0.0,
            drive: 0.1,
            output: 1.0,
        };
        split.process([1.0, 0.0], settings, settings.trim());
        split.process([2.0, 0.0], settings, settings.trim());
        assert_eq!(split.phase, 1.0);
        assert_eq!(split.curves[0].points, [0.5, 0.0, 0.0, 0.0]);
        split.process([3.0, 0.0], settings, settings.trim());
        assert_eq!(split.phase, 0.5);
        assert_eq!(split.curves[0].points, [2.5, 0.5, 0.0, 0.0]);
        assert_eq!(split.curves[1].points, [0.0; 4]);
    }
}
