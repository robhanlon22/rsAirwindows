//! ADClip9 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{Lookahead, SlewLimits},
    noise,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    left: Channel,
    right: Channel,
    noise: noise::Stereo,
    previous_gain: Option<f64>,
}

#[derive(Debug, Default)]
struct Channel {
    clipper: Lookahead,
    dry: f64,
}

#[derive(Debug, Clone, Copy)]
enum Mode {
    Boost,
    Match,
    ClipOnly,
}

struct Settings {
    mode: Mode,
    gain: f64,
    limits: SlewLimits,
}

impl Settings {
    fn new(params: &[f32; 5], sample_rate: f64) -> Self {
        let &[boost, match_gain, noise, ceiling, mode] = params;
        let (mode, drive) = match MODES.index(mode) {
            1 => (Mode::Match, match_gain),
            2 => (Mode::ClipOnly, boost),
            _ => (Mode::Boost, boost),
        };
        let gain = 10.0_f64.powf(f64::from(drive) * 18.0 / 20.0);
        let threshold = 1.0 - (1.0 - f64::from(noise)).powf(2.0);
        let limits = SlewLimits {
            threshold,
            ceiling: 1.0 - (1.0 - f64::from(ceiling)).powf(2.0),
            variation: 1.0 - threshold,
            spacing: (airwindows_dsp::math::scale(sample_rate) as u32).clamp(1, 16),
        };
        Self { mode, gain, limits }
    }
}

impl Channel {
    fn process(&mut self, input: f64, seed: u32, settings: &Settings, delayed_gain: f64) -> f64 {
        // Preserve ClipOnly3's threshold-to-ceiling transition. Even
        // at zero Noise, limit that lift relative to the driven sample.
        const EDGE: SlewLimits = SlewLimits::clip_only3(1);
        const MAX_LIFT: f64 = EDGE.ceiling / EDGE.threshold;

        let driven = input * settings.gain;
        let previous_dry = std::mem::replace(&mut self.dry, driven);
        let peak = previous_dry.abs() * MAX_LIFT;
        let wet = self
            .clipper
            .slew_clip(driven, seed, settings.limits)
            .clamp(-peak, peak);
        match settings.mode {
            Mode::Boost => wet,
            Mode::Match => wet / delayed_gain,
            Mode::ClipOnly => (wet - previous_dry) / delayed_gain,
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params, sample_rate);
        // Each gain belongs to the sample it drove. A control change
        // at a block boundary cannot change the preceding frame's units.
        let mut delayed_gain = self
            .previous_gain
            .replace(settings.gain)
            .unwrap_or(settings.gain);
        for (l, r) in left.iter_mut().zip(right) {
            let [input_l, input_r] = [*l, *r].map(noise::flush_tiny);
            *l = self
                .left
                .process(input_l, self.noise.left, &settings, delayed_gain);
            *r = self
                .right
                .process(input_r, self.noise.right, &settings, delayed_gain);
            delayed_gain = settings.gain;
            self.noise.advance_decorrelated();
        }
    }
}
