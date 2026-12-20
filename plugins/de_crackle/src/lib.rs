//! DeCrackle · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const HISTORY: usize = metadata::MAX_SPAN as usize + 1;

#[derive(Clone, Copy, Default)]
struct Frame {
    raw: [f64; 2],
    filtered: [f64; 2],
    level: f64,
    recorded: bool,
}

#[derive(Default)]
struct Channel {
    samples: [f64; 6],
    angles: [f64; 6],
    target: f64,
    click: f64,
    previous: f64,
}
impl Channel {
    fn filter(&mut self, mut x: f64, rate: f64) -> f64 {
        for (sample, angle) in self.samples.iter_mut().zip(&mut self.angles) {
            *angle = *angle * (1.0 - rate) + (x - *sample) * rate;
            let base = (*sample + *angle * rate) * (1.0 - rate);
            x = base + x * rate;
            *sample = base + x * rate;
        }
        x
    }

    fn suppress(&mut self, dry: f64, filtered: f64, strength: f64, s: &Settings) -> f64 {
        self.target = (self.target - s.release).max(0.0);
        if strength > self.target {
            self.target = strength.min(s.maximum);
        }
        self.click = (self.click + s.release).min(self.target);
        let amount = self.click.min(1.0);
        filtered * amount + dry * (1.0 - amount)
    }

    fn smooth_surface(&mut self, mut x: f64, change: f64, level: f64, s: &Settings) -> f64 {
        if s.surface > 0.0 {
            let weight = (change.abs() / level * s.surface)
                .min(3.14159265358979)
                .sin()
                * 0.5;
            let gate = (s.surface - level * s.surface * 4.0).max(0.0);
            x = self.previous * weight + x * (1.0 - weight);
            x = self.previous * gate + x * (1.0 - gate);
            self.previous = self.previous * gate + x * (1.0 - gate);
        } else {
            self.previous = x;
        }
        x
    }
}

struct Settings {
    filter: f64,
    reference: f64,
    threshold: f64,
    near: usize,
    far: usize,
    trigger: usize,
    output: usize,
    preview: usize,
    release: f64,
    maximum: f64,
    wet: f64,
    surface: f64,
}

impl Settings {
    fn new(rate: f64, controls: [f32; 5]) -> Self {
        let [filter, window, threshold, surface, wet] = controls.map(f64::from);
        let scale = math::scale(rate);
        // Keep the output centered at the longest lookahead. Resize the
        // detector around that sample without changing the audio delay.
        let output = metadata::latency(rate) as usize;
        let span = metadata::span(rate, window) as usize;
        let far = output + span / 2;
        let near = far - span;
        let trigger = ((0.5 + window.powf(3.0)).min(0.999) * span as f64) as usize;
        let offset = (scale * 1.1) as usize;
        // A zero step freezes both attack and release at maximum Window.
        // Allow at least half a fade across the longest lookahead.
        let minimum_step = 0.5 / (output + 1) as f64;
        Self {
            filter: (filter * 0.618 + 0.1).powf(2.0) / scale,
            reference: ((1.0 - window) * 0.618 + 0.1).powf(2.0) / scale,
            threshold: (threshold * 0.618).powf(2.0) - 0.1,
            near,
            far,
            trigger: far - trigger,
            output,
            preview: output.saturating_sub(offset).max(near),
            release: ((1.0 - window).powf(2.0) * 0.2 / scale).max(minimum_step),
            maximum: scale,
            wet,
            surface: (1.0 - (1.0 - surface).powf(3.0)) * 0.9,
        }
    }
}

#[derive(Default)]
struct State {
    monitor: airwindows_dsp::ramp::Switch,
    mix: airwindows_dsp::ramp::Control,
    channels: [Channel; 2],
    reference: [f64; 6],
    history: History<Frame, HISTORY>,
    noise: noise::Stereo,
}

impl State {
    fn reference_level(&mut self, [l, r]: [f64; 2], rate: f64) -> f64 {
        let mut level = (l * r * 64.0).abs();
        for tap in &mut self.reference {
            level = (*tap * (1.0 - rate) + level * rate).abs();
            *tap = *tap * (1.0 - rate) + level * rate;
        }
        level
    }

    fn process(&mut self, raw: [f64; 2], settings: &Settings, rate: f64) -> [f64; 2] {
        // The normal Surface path follows the full repair behind the
        // click monitor. Advance both controls through the lookahead.
        let listen = settings.wet == 0.;
        let monitor = self.monitor.advance(listen, rate);
        let wet = self
            .mix
            .at_rate(if listen { 1. } else { settings.wet }, rate);
        let filtered = std::array::from_fn(|i| self.channels[i].filter(raw[i], settings.filter));
        let level = self.reference_level(raw, settings.reference);
        self.history.push(Frame {
            raw,
            filtered,
            level,
            recorded: true,
        });
        let near = self.history.at(settings.near);
        if !near.recorded {
            // A negative threshold can trigger even on silence. Start the
            // detector when the first real frame enters the window.
            return [0.; 2];
        }
        let background = near.level.max(self.history.at(settings.far).level);
        let reference = self.history.at(settings.preview).raw;
        let output = self.history.at(settings.output);
        let peak = self.history.at(settings.trigger).raw;
        let strength =
            peak.map(|x| ((x.abs() - settings.threshold - background).max(0.0) * 16.0).powf(3.0));
        let volume = background.max(reference[0].abs().max(reference[1].abs())) + 0.001;
        std::array::from_fn(|i| {
            let linked = strength[i].max(strength[1 - i] * 0.618);
            let channel = &mut self.channels[i];
            let dry = output.raw[i];
            let clean = channel.suppress(dry, output.filtered[i], linked, settings);
            let mix = if wet > 0. && wet < 1. {
                clean * wet + dry * (1.0 - wet)
            } else {
                clean
            };
            // At zero mix the monitor plays only the removed clicks.
            // Keep the normal Surface path running behind it.
            let audio = channel.smooth_surface(mix, dry - reference[i], volume, settings);
            (dry - clean) * monitor + audio * (1. - monitor)
        })
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.monitor = Default::default();
        self.mix = Default::default();
        self.history.reset();
        self.reference.fill(0.0);
        self.channels = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(sample_rate, *params);
        for (l, r) in left.iter_mut().zip(right) {
            let raw = self.noise.input(*l, *r);
            let frame = self.process(raw, &settings, sample_rate);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tap_stays_in_the_recorded_window_at_every_span() {
        for rate in [
            44100., 44101., 48000., 88200., 96000., 132300., 176400., 191999., 192000.,
        ] {
            for n in 0..=2048 {
                let window = n as f32 / 2048.;
                let s = Settings::new(rate, [0.5, window, 1., 0., 1.]);
                assert!(s.near <= s.trigger && s.trigger <= s.output);
                assert!(s.near <= s.preview && s.preview <= s.output);
                assert!(s.output <= s.far && s.far < HISTORY);
                assert_eq!(s.output, metadata::METADATA.latency_at(rate) as usize);
                assert_eq!(
                    s.far - s.near,
                    metadata::span(rate, f64::from(window)) as usize
                );
                assert!(s.release > 0.);
            }
        }
    }
}
