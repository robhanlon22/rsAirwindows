//! CrunchCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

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

use airwindows_dsp::reverb::four::Coat;

struct State {
    tank: Coat,
    phase: f64,
    modulation: f64,
    previous: [f64; 2],
    current: [f64; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tank: Coat::default(),
            phase: 1.0,
            modulation: 0.001,
            previous: [0.; 2],
            current: [0.; 2],
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn reflections(&mut self, input: [f64; 2], step: f64) -> [f64; 2] {
        self.phase += step + self.modulation;
        let output = if self.phase > 1.0 {
            self.phase -= 1.0;
            self.previous = self.current;
            self.current = self.tank.process(input).map(|x| x / 16.0);
            self.previous
        } else {
            std::array::from_fn(|i| {
                self.previous[i] - (self.previous[i] - self.current[i]) * self.phase
            })
        };
        let limited = output.map(|x| x.clamp(-1.0, 1.0));
        self.modulation = (limited[0] + limited[1]) * (step * 0.029);
        if step == 0.0 { [0.0; 2] } else { limited }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.phase = 1.0;
        self.modulation = 0.001;
        self.previous = [0.0; 2];
        self.current = [0.0; 2];
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [select, regen, resolution, mix] = *params;
        self.tank.tune(select, regen);
        let step = (f64::from(resolution) * 0.99).powf(2.0) / math::scale(rate);
        let balance = f64::from(mix) * 2.0;
        let dry_gain = (2.0 - balance).min(1.0);
        let wet_gain = balance.min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let wet = self.reflections(dry, step);
            let mixed = std::array::from_fn(|i| wet[i] * wet_gain + dry[i] * dry_gain);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
