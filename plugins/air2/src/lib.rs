//! Air2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    air::{Pair, Triplet},
    clip, math, noise, resample,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Air2",
    "rsaiys",
    &[
        Parameter::new("Hiss", 0.5).linear(-1.0, 1.0),
        Parameter::new("Glitter", 0.5).linear(-1.0, 1.0),
        Parameter::new("Air", 0.5).linear(-1.0, 1.0),
        Parameter::new("Silk", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    interpolation: resample::Interpolator,
    channels: [Channel; 2],
}

#[derive(Debug, Default)]
struct Channel {
    hiss: Pair,
    glitter: Triplet,
    air: [Pair; 2],
    smooth: [f64; 3],
}

#[derive(Debug)]
struct Band {
    intensity: f64,
    damping: f64,
}

impl Band {
    fn new(control: f64, cut: f64) -> Self {
        let level = control * 2.0 - 1.0;
        let level = if level < 0.0 { level * cut } else { level };
        let intensity = -level.powf(3.0);
        Self {
            intensity,
            damping: 1.5 + (intensity * 0.5).abs(),
        }
    }
    fn enabled(&self) -> bool {
        self.intensity.abs() > 0.0001
    }
}

#[derive(Debug)]
struct Settings {
    hiss: Band,
    glitter: Band,
    air: Band,
    silk: f64,
    wet: f64,
    dry: f64,
}
impl Settings {
    fn new(params: &[f32; 5]) -> Self {
        let [hiss, glitter, air, silk, wet] = params.map(f64::from);
        Self {
            hiss: Band::new(hiss, 0.57525),
            glitter: Band::new(glitter, 0.71325),
            air: Band::new(air, 0.5712),
            silk: silk.powf(3.0) * 4.0 + 0.0001,
            wet,
            dry: ((1.0 - wet) * 4.0).min(1.0),
        }
    }

    fn shape(&self, correction: f64) -> f64 {
        let offset = correction * self.silk - 1.0;
        let bent = offset.abs().min(clip::SINE_LIMIT).sin();
        let signed = if offset > 0.0 { bent } else { -bent };
        (signed + 1.0_f64.sin()) / self.silk * 4.0 * self.wet
    }
}

impl Channel {
    fn correction(&mut self, input: f64, settings: &Settings) -> f64 {
        let Settings {
            hiss, glitter, air, ..
        } = settings;
        let mut sum = 0.0;
        if hiss.enabled() {
            sum += self.hiss.process(input, hiss.intensity, hiss.damping);
        }
        if glitter.enabled() {
            sum += self
                .glitter
                .process(input, glitter.intensity, glitter.damping);
        }
        // Bypassing Hiss also holds the bank used by the Air band.
        if air.enabled() {
            sum += self.air[self.hiss.bank()].process(input, air.intensity, air.damping);
        }
        settings.shape(sum)
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.interpolation.configure(math::scale(sample_rate));
        let settings = Settings::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let correction =
                    std::array::from_fn(|ch| self.channels[ch].correction(input[ch], &settings));
                self.interpolation.push(correction);
            }
            let frame = self.interpolation.frame();
            let output = std::array::from_fn(|ch| {
                let wet = self
                    .interpolation
                    .smooth(frame[ch], &mut self.channels[ch].smooth);
                wet + input[ch] * settings.dry
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn air_follows_hiss_clock_only_when_it_ticks() {
        let mut channel = Channel::default();
        let mut params = [0.5, 0.5, 0.9, 0.2, 1.0];
        channel.correction(0.5, &Settings::new(&params));
        assert_eq!(channel.air[0].bank(), 1);
        assert_eq!(channel.air[1].bank(), 0);
        params[0] = 1.0;
        channel.correction(0.5, &Settings::new(&params));
        assert_eq!(channel.air[0].bank(), 1);
        assert_eq!(channel.air[1].bank(), 1);
        params[0] = 0.5;
        channel.correction(0.5, &Settings::new(&params));
        assert_eq!(channel.air[0].bank(), 1);
        assert_eq!(channel.air[1].bank(), 0);
    }
}
