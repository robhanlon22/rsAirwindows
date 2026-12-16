//! Vibrato · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, delay::modulation, noise};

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

#[derive(Debug)]
struct State {
    line: modulation::ModulatedDelay<8192>,
    sweep: f64,
    sweep_b: f64,
    emphasis: modulation::Emphasis,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            line: Default::default(),
            sweep: std::f64::consts::FRAC_PI_2,
            sweep_b: std::f64::consts::FRAC_PI_2,
            emphasis: Default::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn advance(&mut self, speed: f64, fm_speed: f64, fm_depth: f64) {
        use std::f64::consts::TAU;
        self.sweep += speed + fm_speed * self.sweep_b.sin() * fm_depth;
        self.sweep_b += fm_speed;
        if self.sweep > TAU {
            self.sweep -= TAU;
        }
        if self.sweep < 0.0 {
            self.sweep += TAU;
        }
        if self.sweep_b > TAU {
            self.sweep_b -= TAU;
        }
    }

    fn modulate(&mut self, dry: [f64; 2], depth: f64) -> [f64; 2] {
        let input = self.emphasis.process(dry);
        self.line.record(input);
        let offset = depth + depth * self.sweep.sin();
        self.line.tap(offset).map(|x| x * 0.5)
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.line.reset();
        self.sweep = std::f64::consts::FRAC_PI_2;
        self.sweep_b = std::f64::consts::FRAC_PI_2;
        self.emphasis = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [speed, depth, mod_speed, mod_depth, mix] = params.map(f64::from);
        let speed = (0.1 + speed).powf(6.0);
        let depth = depth.powf(3.0) / speed.sqrt() * 4.0;
        let mod_speed = (0.1 + mod_speed).powf(6.0);
        let mod_depth = mod_depth.powf(3.0) / mod_speed.sqrt();
        let wet = mix * 2.0 - 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let output = self.modulate(dry, depth);
            self.advance(speed, mod_speed, mod_depth);
            let frame = if wet != 1.0 {
                std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet.abs()))
            } else {
                output
            };
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
