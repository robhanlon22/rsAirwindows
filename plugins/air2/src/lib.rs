//! Air2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    air::{Pair, Triplet},
    clip, noise,
    ramp::{Controls, Switch},
    resample::{Parallel, WetClock},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    converter: Parallel<Settings>,
    channels: [Channel; 2],
    mix: Controls<2>,
    bands: Controls<4>,
    alternate: Switch,
}

#[derive(Debug, Default)]
struct Channel {
    hiss: Pair,
    glitter: Triplet,
    air: [Pair; 2],
    solo: Pair,
}

#[derive(Debug, Clone, Copy)]
struct Band {
    intensity: f64,
    damping: f64,
}

impl Band {
    fn new(control: f64, cut: f64) -> Self {
        let level = control * 2.0 - 1.0;
        let level = if level < 0.0 { level * cut } else { level };
        let intensity = -level.powf(3.0);
        let intensity = if intensity.abs() > 0.0001 {
            intensity
        } else {
            0.
        };
        Self::at(intensity)
    }

    fn at(intensity: f64) -> Self {
        Self {
            intensity,
            damping: 1.5 + (intensity * 0.5).abs(),
        }
    }
    fn enabled(&self) -> bool {
        self.intensity != 0.
    }
}

#[derive(Debug, Clone, Copy)]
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
        if correction == 0. {
            return 0.;
        }
        let offset = correction * self.silk - 1.0;
        let bent = offset.abs().min(clip::SINE_LIMIT).sin();
        let signed = if offset > 0.0 { bent } else { -bent };
        (signed + 1.0_f64.sin()) / self.silk * 4.0 * self.wet
    }
}

impl Channel {
    fn correction(&mut self, input: f64, settings: &Settings, alternate: f64) -> f64 {
        let Settings {
            hiss, glitter, air, ..
        } = settings;
        let mut sum = self.hiss.process(input, hiss.intensity, hiss.damping);
        sum += self
            .glitter
            .process(input, glitter.intensity, glitter.damping);

        // The original switches Air between a full-rate pair and two
        // alternating pairs as Hiss passes through its dead band. Keep
        // both responses current, including through rapid reversals.
        let solo = self.solo.process(input, air.intensity, air.damping);
        let split = self.air[self.hiss.bank()].process(input, air.intensity, air.damping);
        settings.shape(sum + (solo * (1. - alternate) + split * alternate))
    }
}

impl Kernel<5> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            noise: Default::default(),
            converter: airwindows_dsp::resample::Parallel::prepared(c),
            channels: Default::default(),
            mix: Default::default(),
            bands: Default::default(),
            alternate: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.noise = Default::default();
        self.converter.reset();
        self.channels = Default::default();
        self.mix = Default::default();
        self.bands = Default::default();
        self.alternate = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.converter.configure(sample_rate);
        let mut settings = Settings::new(params);
        let target = [settings.wet, settings.dry];
        for (l, r) in left.iter_mut().zip(right) {
            [settings.wet, settings.dry] = self.mix.follow(target, sample_rate);
            let dry = self.noise.input(*l, *r).map(|x| x * settings.dry);
            if let Some((raw, mut control)) =
                self.converter
                    .capture([*l, *r].map(noise::flush_tiny), dry, settings)
            {
                let alternate = self
                    .alternate
                    .advance(control.hiss.enabled(), WetClock::BASE);
                let [hi, mid, lo, silk] = self.bands.follow(
                    [
                        control.hiss.intensity,
                        control.glitter.intensity,
                        control.air.intensity,
                        control.silk,
                    ],
                    WetClock::BASE,
                );
                control.hiss = Band::at(hi);
                control.glitter = Band::at(mid);
                control.air = Band::at(lo);
                control.silk = silk;
                let input = self.noise.input(raw[0], raw[1]);
                let correction = std::array::from_fn(|ch| {
                    self.channels[ch].correction(input[ch], &control, alternate)
                });
                self.converter.push(correction);
            }
            let (wet, dry) = self.converter.frame();
            let output = std::array::from_fn(|ch| wet[ch] + dry[ch]);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_air_paths_stay_current_when_hiss_is_flat() {
        let mut channel = Channel::default();
        let control = Settings::new(&[0.5, 0.5, 0.9, 0.2, 1.]);
        channel.correction(0.5, &control, 0.);
        assert_eq!(channel.solo.bank(), 1);
        assert_eq!(channel.air[0].bank(), 0);
        assert_eq!(channel.air[1].bank(), 1);
        channel.correction(0.5, &control, 0.);
        assert_eq!(channel.solo.bank(), 0);
        assert_eq!(channel.air[0].bank(), 1);
        assert_eq!(channel.air[1].bank(), 1);
    }
}
