//! Elation · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    convolution::{
        StereoHistory, consoles,
        preamp::{Colored, Personality, Transfer},
    },
    noise, ramp,
};

airwindows_dsp::plugin!(stereo, Colored<State,Blend>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    history: StereoHistory<{ consoles::VIBE.len() }>,
    bank: usize,
    noise: noise::Stereo,
    color: Personality,
    levels: ramp::Levels<5>,
}

#[derive(Debug, Default)]
struct Channel {
    before: Compressor,
    after: Compressor,
    previous: f64,
}

#[derive(Debug)]
struct Compressor {
    gain: [f64; 2],
    previous: f64,
}

impl Default for Compressor {
    fn default() -> Self {
        Self {
            gain: [1.0; 2],
            previous: 0.,
        }
    }
}

impl Compressor {
    fn process(&mut self, input: f64, bank: usize, s: &Settings) -> f64 {
        let magnitude = input.abs();
        let level = magnitude.min(std::mem::replace(&mut self.previous, magnitude));
        if level > 2.0 {
            // Sustained overload attenuates both banks before the active
            // bank applies its current gain to the audio.
            for gain in &mut self.gain {
                *gain = (*gain + 1. / level) * 0.5;
            }
        }
        let gain = &mut self.gain[bank];
        let output = input * *gain;
        let peak = level * *gain;
        if peak > s.threshold {
            let target = s.threshold / peak;
            *gain = (*gain + *gain + target) / 3.;
        } else if *gain < 1.0 {
            // Each bank runs at half rate. Keep the calibrated attack and
            // faster releases, but decay the gain deficit with at most a
            // 200 ms time constant even after Drive has been turned down.
            let deficit = 1.0 - *gain;
            *gain += (deficit * s.recovery).powf(7.).max(deficit * s.release);
        }
        output
    }
}

struct Settings {
    drive: f64,
    color: f64,
    active: bool,
    threshold: f64,
    recovery: f64,
    release: f64,
    wet: f64,
    output: f64,
}

fn boost(level: f64) -> f64 {
    if level > 1.0 { level * level } else { level }
}

impl Settings {
    fn new(rate: f64, params: &[f32; 4]) -> Self {
        let [wet, personality, drive, output] = params.map(f64::from);
        let color = boost(personality * 3.0).sqrt();
        let drive = drive * 3.0;
        Self {
            threshold: (6.0 - drive) / 6.0,
            recovery: drive / 32.0,
            release: 10. / rate,
            drive: boost(drive) * (1.0 + 0.226 * color),
            color,
            active: color > 0.,
            wet,
            output,
        }
    }
}

#[derive(Default)]
struct Blend(ramp::Levels<2>);
impl Transfer for Blend {
    fn sample(&mut self, input: [f64; 2], params: &[f32; 4], rate: f64) -> [f64; 2] {
        let [wet, gain] = self
            .0
            .follow([f64::from(params[0]), f64::from(params[3])], rate);
        input.map(|x| x * (1. - wet) * gain)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut settings = Settings::new(sample_rate, params);
        let color = settings.color;
        let levels = [
            settings.drive,
            settings.output,
            settings.wet,
            settings.threshold,
            settings.recovery,
        ];
        for (l, r) in left.iter_mut().zip(right) {
            (settings.color, settings.active) =
                self.color.follow(color, sample_rate, consoles::VIBE.len());
            [
                settings.drive,
                settings.output,
                settings.wet,
                settings.threshold,
                settings.recovery,
            ] = self.levels.follow(levels, sample_rate);
            let dry = self.noise.high_gain_input(*l, *r);
            let seeds = [self.noise.left, self.noise.right];
            let driven = std::array::from_fn(|i| {
                self.channels[i]
                    .before
                    .process(dry[i] * settings.drive, self.bank, &settings)
            });
            let response = if settings.active { consoles::VIBE } else { &[] };
            let colored = self.history.color_scaled(driven, settings.color, response);
            let frame = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let compressed = channel.after.process(colored[i], self.bank, &settings);
                let mix = f64::from(seeds[i]) / noise::UINT_MAX * 0.054;
                let smooth = compressed * (1. - mix) + channel.previous * mix;
                channel.previous = compressed;
                (smooth * settings.wet + dry[i] * (1. - settings.wet)) * settings.output
            });
            self.bank ^= 1;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn a_loud_burst_does_not_suppress_the_next_phrase() {
    airwindows_validation::checks::recovery::assert_return(&DESCRIPTOR, 0.95, Some((2, 1.)));
}
