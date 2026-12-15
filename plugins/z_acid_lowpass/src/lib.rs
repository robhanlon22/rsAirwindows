//! ZAcidLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, filters::drive, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ZAcidLowpass",
    "rszacd",
    &[
        Parameter::new("Cutoff", 0.5),
        Parameter::new("Over", 0.0),
        Parameter::new("Under", 1.0),
        Parameter::new("Meltdwn", 0.0),
        Parameter::new("Drive", 0.1),
        Parameter::new("Output", 1.0),
    ],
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

impl Default for Settings {
    fn default() -> Self {
        // The very first block ramps from the raw factory controls.
        Self {
            cutoff: 0.5,
            over: 0.0,
            under: 1.0,
            meltdown: 0.0,
            drive: 0.1,
            output: 1.0,
        }
    }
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

    fn interpolate(self, target: Self, ramp: ramp::Ramp) -> Self {
        Self {
            cutoff: ramp.between(self.cutoff, target.cutoff),
            over: ramp.between(self.over, target.over),
            under: ramp.between(self.under, target.under),
            meltdown: ramp.between(self.meltdown, target.meltdown),
            drive: ramp.between(self.drive, target.drive),
            output: ramp.between(self.output, target.output),
        }
    }
}

#[derive(Debug, Default)]
struct Curve {
    points: [f64; 4],
    sum: f64,
}

impl Curve {
    fn sample(&mut self, input: f64, settings: Settings, advance: bool, t: f64) -> f64 {
        self.sum += input * settings.cutoff;
        if advance {
            let next = self.sum * (1.0 - settings.meltdown) + input * settings.meltdown;
            self.sum = 0.0;
            let [a, b, c, _] = self.points;
            self.points = [next, a, b, c];
        }
        let low = self.interpolate(t);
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
    fn process(&mut self, input: [f64; 2], settings: Settings) -> [f64; 2] {
        self.phase += settings.cutoff;
        let advance = self.phase > 1.0;
        if advance {
            self.phase -= 1.0;
        }
        let half = settings.cutoff * 0.5;
        let t = self.phase * (1.0 - half.powf(1.0 / half));
        std::array::from_fn(|ch| self.curves[ch].sample(input[ch], settings, advance, t))
    }
}

#[derive(Debug, Default)]
struct State {
    previous: Settings,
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
        let target = Settings::new(params, math::scale(rate));
        let previous = std::mem::replace(&mut self.previous, target);
        let tuning = drive::OutputTuning::new(rate, (15500.0, 0.935), 1.0);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let settings = previous.interpolate(target, ramp);
            let driven = self.split.process(input, settings);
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
    fn cycle_accumulates_through_one_and_carries_the_remainder() {
        let mut split = Split::default();
        let settings = Settings::default();
        split.process([1.0, 0.0], settings);
        split.process([2.0, 0.0], settings);
        assert_eq!(split.phase, 1.0);
        assert_eq!(split.curves[0].points, [0.5, 0.0, 0.0, 0.0]);
        split.process([3.0, 0.0], settings);
        assert_eq!(split.phase, 0.5);
        assert_eq!(split.curves[0].points, [2.5, 0.5, 0.0, 0.0]);
        assert_eq!(split.curves[1].points, [0.0; 4]);
    }
}
