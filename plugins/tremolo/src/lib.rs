//! Tremolo · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, clip, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Tremolo",
    "rstrem",
    &[Parameter::new("Speed", 0.5), Parameter::new("Depth", 1.0)],
);

struct State {
    phase: f64,
    speed: f64,
    depth: f64,
    last: [f64; 2],
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            phase: std::f64::consts::FRAC_PI_2,
            speed: 1.0,
            depth: 0.0,
            last: [1000.0; 2],
            noise: Default::default(),
        }
    }
}

struct Modulation {
    level: f64,
    thickness: f64,
    depth: f64,
}
impl Modulation {
    fn apply(&self, input: f64) -> f64 {
        let angle = input.abs().min(clip::SINE_LIMIT);
        let shaped = if self.thickness > 0.0 {
            angle.sin()
        } else {
            1.0 - angle.cos()
        };
        let mix = self.thickness.abs();
        let saturated = if input > 0.0 {
            input * (1.0 - mix) + shaped * mix
        } else {
            input * (1.0 - mix) - shaped * mix
        };
        input * (1.0 - self.depth) + saturated * (1.0 - self.level) * 2.0 * self.depth
    }
}
impl State {
    fn advance(&mut self, scale: f64) -> Modulation {
        let offset = self.phase.sin().abs();
        self.phase += (0.0001 + self.speed / 1000.0) / scale;
        if self.phase > std::f64::consts::PI {
            self.phase -= std::f64::consts::PI;
        }
        let density = (1.0 - self.depth) * 2.0 - 1.0;
        let level = if density > 0.0 {
            offset * (1.0 - density) + offset.sin() * density
        } else {
            offset * (1.0 + density) + (1.0 - offset.cos()) * -density
        };
        Modulation {
            level,
            thickness: (level * 2.0 - 1.0) * (1.0 + self.depth.powf(9.0)),
            depth: 1.0 - (1.0 - self.depth).powf(5.0),
        }
    }
}
impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let [speed, depth] = params.map(f64::from);
        let speed = speed.powf(4.0);
        let chase = |previous: f64, target: f64| 300.0 / ((previous - target).abs() + 1.0);
        let a = chase(self.last[0], speed);
        let b = chase(self.last[1], depth);
        self.last = [speed, depth];
        for (l, r) in left.iter_mut().zip(right) {
            self.speed = (self.speed * a + speed) / (a + 1.0);
            self.depth = (self.depth * b + depth) / (b + 1.0);
            let modulation = self.advance(scale);
            let frame = self.noise.input(*l, *r).map(|x| modulation.apply(x));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
