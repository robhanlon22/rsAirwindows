//! Air2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    air::{Pair, Triplet},
    clip, math, noise, resample,
    stages::Idle,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    interpolation: resample::Smoothed,
    channels: [Channel; 2],
    hiss_idle: Idle,
    glitter_idle: Idle,
    air_idle: [Idle; 2],
}

#[derive(Debug, Default)]
struct Channel {
    hiss: Pair,
    glitter: Triplet,
    air: [Pair; 2],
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
        let intensity = if intensity.abs() > 0.0001 {
            intensity
        } else {
            0.
        };
        Self {
            intensity,
            damping: 1.5 + (intensity * 0.5).abs(),
        }
    }
    fn enabled(&self) -> bool {
        self.intensity != 0.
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

impl State {
    fn prepare_bands(&mut self, settings: &Settings, frames: usize) {
        let updates = self.interpolation.updates(frames);
        let hiss = settings.hiss.enabled();
        if updates.resumed(&mut self.hiss_idle, hiss) {
            for channel in &mut self.channels {
                channel.hiss.clear_history();
            }
        }
        if updates.resumed(&mut self.glitter_idle, settings.glitter.enabled()) {
            for channel in &mut self.channels {
                channel.glitter = Triplet::default();
            }
        }

        // Hiss changes phase before Air runs. Both channels use that
        // same phase. With Hiss bypassed only one Air bank advances.
        let first = self.channels[0].hiss.bank() ^ usize::from(hiss);
        let air = settings.air.enabled();
        for (bank, idle) in self.air_idle.iter_mut().enumerate() {
            let resumed = if hiss {
                updates.alternating(bank != first).resumed(idle, air)
            } else {
                updates.resumed(idle, air && bank == first)
            };
            if resumed {
                for channel in &mut self.channels {
                    channel.air[bank].clear_history();
                }
            }
        }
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
        self.prepare_bands(&settings, left.len());
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let correction =
                    std::array::from_fn(|ch| self.channels[ch].correction(input[ch], &settings));
                self.interpolation.push(correction);
            }
            let wet = self.interpolation.frame();
            let output = std::array::from_fn(|ch| wet[ch] + input[ch] * settings.dry);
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
