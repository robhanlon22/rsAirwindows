//! ZAcidLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::drive, math, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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

    fn interpolate(self, target: Self, ramp: ramp::Ramp) -> Self {
        Self {
            cutoff: ramp.between_or_hold(self.cutoff, target.cutoff),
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
    fn process(&mut self, input: [f64; 2], settings: Settings, trim: f64) -> [f64; 2] {
        self.phase += settings.cutoff;
        let advance = self.phase > 1.0;
        if advance {
            self.phase -= 1.0;
        }
        let t = self.phase * trim;
        std::array::from_fn(|ch| self.curves[ch].sample(input[ch], settings, advance, t))
    }
}

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    previous: Option<Settings>,
    split: Split,
    output: drive::OutputStage,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let target = Settings::new(params, math::scale(rate));
        let previous = span.retarget(&mut self.previous, target, Settings::interpolate);
        let fixed_trim = (previous.cutoff == target.cutoff).then(|| target.trim());
        let tuning = self.output.prepare(rate, (15500.0, 0.935), 1.0);
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.high_gain_input(*l, *r);
            let settings = previous.interpolate(target, ramp);
            let trim = fixed_trim.unwrap_or_else(|| settings.trim());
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
