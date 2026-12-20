//! Elation · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    convolution::{
        History, consoles,
        preamp::{Personality, Smear},
    },
    delay::{FractionalTap, Interval},
    noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    bank: usize,
    noise: noise::Stereo,
    color: Personality,
    levels: ramp::Controls<5>,
}

#[derive(Debug, Default)]
struct Channel {
    before: Compressor,
    color: History<{ consoles::VIBE.len() }>,
    after: Compressor,
    smear: Smear,
}

#[derive(Debug)]
struct Compressor {
    gain: [f64; 2],
    previous: Interval,
}

impl Default for Compressor {
    fn default() -> Self {
        Self {
            gain: [1.0; 2],
            previous: Interval::default(),
        }
    }
}

impl Compressor {
    fn process(&mut self, input: f64, bank: usize, s: &Settings) -> f64 {
        let level = input.abs().min(self.previous.delay(input, s.tap).abs());
        if level > 2.0 {
            // Sustained overload attenuates both banks before the active
            // bank applies its current gain to the audio.
            for gain in &mut self.gain {
                *gain = *gain * s.over + (1. / level) * (1. - s.over);
            }
        }
        let gain = &mut self.gain[bank];
        let output = input * *gain;
        let peak = level * *gain;
        if peak > s.threshold {
            let target = s.threshold / peak;
            if s.scale == 1. {
                *gain = (*gain + *gain + target) / 3.;
            } else {
                *gain = *gain * s.attack + target * (1. - s.attack);
            }
        } else if *gain < 1.0 {
            // Each bank runs at half rate. Keep the calibrated attack and
            // faster releases, but decay the gain deficit with at most a
            // 200 ms time constant even after Drive has been turned down.
            let deficit = 1.0 - *gain;
            *gain += ((deficit * s.recovery).powf(7.0) / s.scale).max(deficit * s.release);
        }
        output
    }
}

struct Settings {
    tap: FractionalTap,
    scale: f64,
    over: f64,
    attack: f64,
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
        let scale = airwindows_dsp::math::scale(rate);
        Self {
            scale,
            tap: FractionalTap::new(scale),
            over: 0.5f64.powf(1. / scale),
            attack: (2_f64 / 3.).powf(1. / scale),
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

impl Channel {
    fn process(&mut self, dry: f64, bank: usize, seed: u32, s: &Settings) -> f64 {
        let mut sample = self.before.process(dry * s.drive, bank, s);
        if s.active {
            sample = self.color.color(sample, s.color, consoles::VIBE);
        }
        let compressed = self.after.process(sample, bank, s);
        let mix = f64::from(seed) / noise::UINT_MAX * 0.054;
        let smooth = compressed * (1.0 - mix) + self.smear.previous(s.scale) * mix;
        self.smear.record(compressed);
        (smooth * s.wet + dry * (1.0 - s.wet)) * s.output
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
        for channel in &mut self.channels {
            channel.color.configure(sample_rate);
        }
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
            let dry = self.noise.input(*l, *r);
            let seeds = [self.noise.left, self.noise.right];
            let frame = std::array::from_fn(|i| {
                self.channels[i].process(dry[i], self.bank, seeds[i], &settings)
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
