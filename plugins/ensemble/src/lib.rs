//! Ensemble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::modulation::{ChorusLine, advance_phase},
    math, noise, ramp,
};
use std::f64::consts::FRAC_PI_2;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// At 192 kHz the last tap reaches 49 * 0.002 / 0.4^10 * 192000/44100
// frames, plus the half-sample offset and the interpolation wings.
const SPAN: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Layout {
    count: usize,
    speed: f64,
    depth: f64,
    volume: f64,
}

#[derive(Debug, Clone)]
struct Voices {
    layout: Option<Layout>,
    taps: [(f64, f64, f64); 48],
    phase: [f64; 48],
}

impl Default for Voices {
    fn default() -> Self {
        Self {
            layout: None,
            taps: [(0., 0., 0.); 48],
            phase: [FRAC_PI_2; 48],
        }
    }
}

impl Voices {
    fn read(
        &mut self,
        layout: Layout,
        delay: &ChorusLine<SPAN>,
        mut sum: [f64; 2],
        scale: f64,
    ) -> [f64; 2] {
        let taps = &mut self.taps[..layout.count];
        if self.layout != Some(layout) {
            self.layout = Some(layout);
            let count = layout.count as f64;
            let spacing = std::f64::consts::PI / count;
            for (index, voice) in taps.iter_mut().enumerate() {
                let n = (index + 1) as f64;
                *voice = (
                    layout.depth * n,
                    spacing * index as f64,
                    layout.speed / (1. + n / count),
                );
            }
        }
        for (&(start, phase, step), sweep) in taps.iter().zip(&mut self.phase) {
            delay.tap(
                &mut sum,
                start + layout.depth * (*sweep + phase).sin(),
                scale,
            );
            advance_phase(sweep, step);
        }
        sum.map(|x| x / layout.volume)
    }
}

#[derive(Debug, Default)]
struct State {
    delay: ChorusLine<SPAN>,
    voices: [Voices; 2],
    fade: ramp::Crossfade<Layout>,
    controls: ramp::Controls<2>,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.voices = Default::default();
        self.fade = Default::default();
        self.controls = Default::default();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [voices, fullness, brighten, wet] = *params;
        let scale = math::scale(rate.clamp(44100., 192000.));
        let speed = (0.4 + f64::from(fullness / 12.0)).powf(10.0);
        let count = (f64::from(voices) * 46.0 + 2.9).floor();
        let layout = Layout {
            count: count as usize,
            speed: speed / scale,
            depth: 0.002 / speed,
            volume: 4. * count.sqrt(),
        };
        for (l, r) in left.iter_mut().zip(right) {
            let [tone, mix] = self
                .controls
                .follow([f64::from(brighten), f64::from(wet)], rate);
            let dry = self.noise.float_history_input(*l, *r);
            let direct = self.delay.record(dry, tone, scale);
            let echo = self
                .fade
                .render_with(layout, rate, &mut self.voices, |layout, voices| {
                    voices.read(layout, &self.delay, direct, scale)
                });
            [*l, *r] = self.noise.output(math::mix(dry, echo, mix), precision);
        }
    }
}
