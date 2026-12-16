//! Chamber2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math, noise,
    resample::Smoothed,
    reverb::{
        StereoDelay,
        galactic::{Tank, chamber_lengths},
    },
};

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

const RATIO: f64 = 0.6180339887498949;

#[derive(Debug)]
struct State {
    tank: Tank,
    predelay: StereoDelay,
    previous: [[f64; 2]; 4],
    interpolation: Smoothed,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tank: Tank::new([[9900; 4]; 3]),
            predelay: StereoDelay::new(99),
            previous: [[0.0; 2]; 4],
            interpolation: Smoothed::default(),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.predelay.reset();
        self.previous = [[0.0; 2]; 4];
        self.interpolation = Smoothed::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        self.interpolation.configure(scale);
        let [delay, regen, thickness, mix] = params.map(f64::from);
        let size = delay * 0.9 + 0.1;
        let regen = (1.0 - (1.0 - regen).powf(2.0)) * 0.123;
        let ratio = RATIO + (1.0 - RATIO) * (1.0 - thickness);
        let damping = (1.0 - ratio) * 0.381966011250105;
        let predelay = (9900.0 * size).sqrt() as usize;
        let lengths = chamber_lengths((9900.0 * size) as usize, ratio);
        let wet_gain = (mix * 2.0).clamp(0.0, 1.0);
        let dry_gain = (2.0 - mix * 2.0).clamp(0.0, 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let input = self.predelay.push(dry, predelay);
                self.tank.smooth_feedback(&mut self.previous, damping);
                self.interpolation
                    .push(self.tank.process(input, &lengths, regen));
                // Only the first and third feedback lines cross channels.
                self.tank.cross_feedback(&[0, 2]);
            }
            let wet = self.interpolation.frame();
            let mixed = std::array::from_fn(|ch| wet[ch] * wet_gain + dry[ch] * dry_gain);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
