//! ADClip9 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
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

impl Channel {
    fn process(&mut self, input: f64, seed: u32, limits: SlewLimits, gain: f64, mode: Mode) -> f64 {
        let driven = input * gain;
        let previous_dry = std::mem::replace(&mut self.dry, driven);
        let wet = self.clipper.slew_clip(driven, seed, limits);
        match mode {
            Mode::Boost => wet,
            Mode::Match => wet / gain,
            Mode::ClipOnly => (wet - previous_dry) / gain,
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        _precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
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
        for (l, r) in left.iter_mut().zip(right) {
            let [input_l, input_r] = self.noise.input(*l, *r);
            *l = self
                .left
                .process(input_l, self.noise.left, limits, gain, mode);
            *r = self
                .right
                .process(input_r, self.noise.right, limits, gain, mode);
            noise::xorshift(&mut self.noise.left);
            noise::xorshift(&mut self.noise.right);
            noise::decorrelate(self.noise.left, &mut self.noise.right);
        }
    }
}
