//! DeCrackle · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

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

const MAX_WINDOW: i32 = 1600;

#[derive(Clone, Copy, Default)]
struct Frame {
    raw: [f64; 2],
    filtered: [f64; 2],
    level: f64,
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
        let mixed = filtered * amount + dry * (1.0 - amount);
        if s.wet == 0.0 {
            dry - mixed
        } else if s.wet < 1.0 {
            mixed * s.wet + dry * (1.0 - s.wet)
        } else {
            mixed
        }
    }
    fn smooth_surface(&mut self, mut x: f64, change: f64, level: f64, s: &Settings) -> f64 {
        if s.surface > 0.0 && s.wet > 0.0 {
            let weight = (change.abs() / level * s.surface)
                .min(3.14159265358979)
                .sin()
                * 0.5;
            let gate = (s.surface - level * s.surface * 4.0).max(0.0);
            x = self.previous * weight + x * (1.0 - weight);
            x = self.previous * gate + x * (1.0 - gate);
            self.previous = self.previous * gate + x * (1.0 - gate);
        }
        x
    }
}
struct Settings {
    filter: f64,
    reference: f64,
    threshold: f64,
    delay: i32,
    trigger: i32,
    center: i32,
    offset: i32,
    release: f64,
    maximum: f64,
    wet: f64,
    surface: f64,
}

impl Settings {
    fn new(rate: f64, controls: [f32; 5]) -> Self {
        let [filter, window, threshold, surface, wet] = controls.map(f64::from);
        let scale = math::scale(rate);
        // The shortest windows use signed delays of -2 and -1.
        let samples = (window * (f64::from(MAX_WINDOW / 8) * scale)) as i32;
        let delay = (samples - 2).min(MAX_WINDOW - 1);
        Self {
            filter: (filter * 0.618 + 0.1).powf(2.0) / scale,
            reference: ((1.0 - window) * 0.618 + 0.1).powf(2.0) / scale,
            threshold: (threshold * 0.618).powf(2.0) - 0.1,
            delay,
            trigger: ((0.5 + window.powf(3.0)).min(0.999) * f64::from(delay)) as i32,
            center: delay / 2,
            offset: (scale * 1.1) as i32,
            release: (1.0 - window).powf(2.0) * 0.2 / scale,
            maximum: scale,
            wet,
            surface: (1.0 - (1.0 - surface).powf(3.0)) * 0.9,
        }
    }
}

struct State {
    channels: [Channel; 2],
    reference: [f64; 6],
    history: Box<[Frame]>,
    cursor: i32,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            channels: Default::default(),
            reference: [0.0; 6],
            history: vec![Frame::default(); MAX_WINDOW as usize + 5].into_boxed_slice(),
            cursor: 1,
            noise: Default::default(),
        }
    }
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
    fn delayed(&self, delay: i32, offset: i32) -> Frame {
        // Preserve the signed offsets of the shortest two Window settings.
        let index = self.cursor + offset;
        self.history[if index > delay {
            index - (delay + 1)
        } else {
            index
        } as usize]
    }
}
impl Kernel<5> for State {
    fn reset(&mut self) {
        self.history.fill(Frame::default());
        self.reference.fill(0.0);
        self.cursor = 1;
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
            let filtered =
                std::array::from_fn(|i| self.channels[i].filter(raw[i], settings.filter));
            let level = self.reference_level(raw, settings.reference);
            self.history[self.cursor as usize] = Frame {
                raw,
                filtered,
                level,
            };
            self.cursor += 1;
            if self.cursor > settings.delay {
                self.cursor = 0;
            }
            let background = level.max(self.delayed(settings.delay, 0).level);
            let reference = self
                .delayed(settings.delay, settings.center + settings.offset)
                .raw;
            let output = self.delayed(settings.delay, settings.center);
            let peak = self.delayed(settings.delay, settings.trigger).raw;
            let strength = peak
                .map(|x| ((x.abs() - settings.threshold - background).max(0.0) * 16.0).powf(3.0));
            let volume = background.max(reference[0].max(reference[1])) + 0.001;
            let frame = std::array::from_fn(|i| {
                let linked = strength[i].max(strength[1 - i] * 0.618);
                let filtered =
                    self.channels[i].suppress(output.raw[i], output.filtered[i], linked, &settings);
                self.channels[i].smooth_surface(
                    filtered,
                    output.raw[i] - reference[i],
                    volume,
                    &settings,
                )
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
