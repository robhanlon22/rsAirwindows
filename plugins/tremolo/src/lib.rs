//! Tremolo · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, math, noise, ramp::Chase};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

struct State {
    phase: f64,
    speed: Chase,
    depth: Chase,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            phase: std::f64::consts::FRAC_PI_2,
            speed: Chase::default(),
            depth: Chase::default(),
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
        let speed = self.speed.advance();
        let depth = self.depth.advance();
        let offset = self.phase.sin().abs();
        self.phase += (0.0001 + speed / 1000.0) / scale;
        if self.phase > std::f64::consts::PI {
            self.phase -= std::f64::consts::PI;
        }
        let density = (1.0 - depth) * 2.0 - 1.0;
        let level = if density > 0.0 {
            offset * (1.0 - density) + offset.sin() * density
        } else {
            offset * (1.0 + density) + (1.0 - offset.cos()) * -density
        };
        Modulation {
            level,
            thickness: (level * 2.0 - 1.0) * (1.0 + depth.powf(9.0)),
            depth: 1.0 - (1.0 - depth).powf(5.0),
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
        self.speed.set(speed.powf(4.0));
        self.depth.set(depth);
        for (l, r) in left.iter_mut().zip(right) {
            let modulation = self.advance(scale);
            let frame = self.noise.input(*l, *r).map(|x| modulation.apply(x));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
