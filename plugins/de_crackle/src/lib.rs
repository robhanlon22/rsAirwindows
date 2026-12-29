//! DeCrackle · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{FractionalTap, History},
    filters::angle::{Pole, Tuning},
    math, noise,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<State, 5, 0b1111>;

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
    poles: [Pole; 6],
    target: f64,
    click: f64,
    previous: f64,
}
impl Channel {
    fn suppress(&mut self, dry: f64, filtered: f64, strength: f64, s: &Settings) -> f64 {
        self.target = (self.target - s.release).max(0.0);
        if strength > self.target {
            self.target = strength.min(1.);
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
            // Two blends form the output. The third commits it to
            // memory. Retune that one delay, keeping all three gains.
            let previous = self.previous;
            let amount = (1. - weight) * (1. - gate) * (1. - gate);
            let delayed =
                previous + s.warp * amount * (x - previous) / (1. - s.warp * (1. - amount));
            x = delayed * weight + x * (1.0 - weight);
            x = delayed * gate + x * (1.0 - gate);
            let next = delayed * gate + x * (1.0 - gate);
            self.previous = next + s.warp * (next - previous);
        } else {
            self.previous = x;
        }
        x
    }
}

struct Settings {
    filter: Tuning,
    reference: Tuning,
    threshold: f64,
    near: f64,
    far: f64,
    trigger: f64,
    output: usize,
    preview: FractionalTap,
    release: f64,
    warp: f64,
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
        let center = output as f64;
        let half = (window * 100. - 1.).max(0.);
        let radius = (half * scale).min(center);
        let near = center - radius;
        // The original trigger moves from the playback head to one
        // tick inside the widest window. Join the integer half-window
        // positions, retaining the original timing at every percent.
        let lead = |n: f64| {
            let position = (n + 1.) / 100.;
            ((0.5 + position.powf(3.)).min(0.999) * (n * 2.)).floor() - n
        };
        let lo = half.floor();
        let before = lead(lo) + (lead(lo + 1.) - lead(lo)) * (half - lo);
        // Both six-stage filters update position twice. The rectifier
        // has the same transfer at zero angle feedback.
        let filter = Tuning::new((filter * 0.618 + 0.1).powf(2.), 1., rate);
        let reference = Tuning::new(((1. - window) * 0.618 + 0.1).powf(2.), 0., rate);
        Self {
            filter,
            reference,
            threshold: (threshold * 0.618).powf(2.0) - 0.1,
            near,
            far: center + radius,
            trigger: (center - before * scale).max(near),
            output,
            preview: FractionalTap::new((center - scale).max(near)),
            // The target peaks at one. Its entire descent lasts the
            // original number of seconds, including at maximum Window.
            release: ((1. - window).powf(2.) * 0.2).max(0.005) / scale,
            warp: (44100. - rate) / (44100. + rate),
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
    reference: [Pole; 6],
    history: History<Frame, HISTORY>,
    noise: noise::Stereo,
}

impl State {
    fn magnitude(&self, age: f64, value: impl Fn(Frame) -> f64) -> f64 {
        let i = age as usize;
        let x = value(self.history.at(i)).abs();
        let y = value(self.history.at((i + 1).min(HISTORY - 1))).abs();
        x + (y - x) * age.fract()
    }

    fn process(&mut self, raw: [f64; 2], settings: &Settings, rate: f64) -> [f64; 2] {
        // The normal Surface path follows the full repair behind the
        // click monitor. Advance both controls through the lookahead.
        let listen = settings.wet == 0.;
        let monitor = self.monitor.advance(listen, rate);
        let wet = self
            .mix
            .at_rate(if listen { 1. } else { settings.wet }, rate);
        let filtered = std::array::from_fn(|i| {
            self.channels[i]
                .poles
                .iter_mut()
                .fold(raw[i], |x, pole| settings.filter.apply(pole, x))
        });
        let level = self
            .reference
            .iter_mut()
            .fold((raw[0] * raw[1] * 64.).abs(), |x, pole| {
                settings.reference.apply(pole, x).abs()
            });
        self.history.push(Frame {
            raw,
            filtered,
            level,
            recorded: true,
        });
        if !self.history.at(settings.near as usize).recorded {
            // A negative threshold can trigger even on silence. Start the
            // detector when the first real frame enters the window.
            return [0.; 2];
        }
        // Interpolate magnitudes. A signed read would make the
        // detector blind between two samples of opposite polarity.
        let level = |age| self.magnitude(age, |x| x.level);
        let background = level(settings.near).max(level(settings.far));
        let reference: [f64; 2] =
            std::array::from_fn(|ch| settings.preview.read(|i| self.history.at(i).raw[ch]));
        let output = self.history.at(settings.output);
        let peak = [0, 1].map(|ch| self.magnitude(settings.trigger, |x| x.raw[ch]));
        let strength =
            peak.map(|x| ((x - settings.threshold - background).max(0.0) * 16.0).powf(3.0));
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
        self.reference.fill(Pole::default());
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
    fn only_zero_monitors_removed_clicks() {
        for precision in [Precision::Single, Precision::Double] {
            let mut state = State::default();
            for wet in [0., f32::MIN_POSITIVE, 0.001, 0., 0.001] {
                let mut l = [0.125; 256];
                let mut r = [-0.125; 256];
                state.render(precision, 44_100., &[0.5, 1., 1., 0., wet], &mut l, &mut r);
                let expected = if wet == 0. { 0. } else { 0.125 };
                assert!((l[255] - expected).abs() < 1e-7, "wet {wet}: {}", l[255]);
                assert!((r[255] + expected).abs() < 1e-7);
                assert!(l.windows(2).all(|w| (w[1] - w[0]).abs() < 0.002));
            }
        }
    }

    #[test]
    fn each_tap_stays_in_the_recorded_window_at_every_span() {
        for rate in [
            44100., 44101., 48000., 88200., 96000., 132300., 176400., 191999., 192000.,
        ] {
            for n in 0..=2048 {
                let window = n as f32 / 2048.;
                let s = Settings::new(rate, [0.5, window, 1., 0., 1.]);
                assert!(s.near <= s.trigger && s.trigger <= s.output as f64);
                let age = s.preview.read(|i| i as f64);
                assert!(s.near <= age + 1e-9 && age <= s.output as f64 + 1e-9);
                assert!(s.output as f64 <= s.far && s.far < HISTORY as f64);
                assert_eq!(s.output, metadata::METADATA.latency_at(rate) as usize);
                let span = (f64::from(window) * 200. - 2.).max(0.) * rate / 44100.;
                assert!(((s.far - s.near) - span).abs() <= 1.);
                assert!(s.release > 0.);
            }
        }
    }
}
