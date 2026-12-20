//! ADClip9 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{Lookahead, SlewLimits, Timed},
    noise,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 5, 0b1111>, metadata::METADATA);

type Clipper = Timed<Stereo, 2>;

#[derive(Debug, Default)]
struct State {
    clips: Clipper,
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Stereo {
    left: Channel,
    right: Channel,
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
    fn new(params: &[f32; 5]) -> Self {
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
            spacing: 1,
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
        self.clips.prepare(sample_rate);
        let settings = Settings::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let [input_l, input_r] = [*l, *r].map(noise::flush_tiny);
            [*l, *r] = self.clips.process_frame(|stereo| {
                // Each phase keeps the gain that drove its pending sample.
                let gain = stereo
                    .previous_gain
                    .replace(settings.gain)
                    .unwrap_or(settings.gain);
                [
                    stereo
                        .left
                        .process(input_l, self.noise.left, &settings, gain),
                    stereo
                        .right
                        .process(input_r, self.noise.right, &settings, gain),
                ]
            });
            self.noise.advance_decorrelated();
        }
    }
}
