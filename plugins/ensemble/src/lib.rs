//! Ensemble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::modulation::{ChorusLine, advance_phase},
    noise, ramp,
};
use std::f64::consts::FRAC_PI_2;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Calibrated<
        State,
        4,
        airwindows_dsp::delay::modulation::ChorusDirect,
        44100,
        airwindows_dsp::resample::Blend<3>,
    >,
    4,
    0b1000,
>;

// All 48 voices share a 44.1 kHz delay line. The longest tap is
// 49 * 0.002 / 0.4^10 frames plus two interpolation neighbors.
const SPAN: usize = 1024;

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
    fn read(&mut self, layout: Layout, delay: &ChorusLine<SPAN>, mut sum: [f64; 2]) -> [f64; 2] {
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
        // Calculate the independent oscillators before the ordered
        // accumulation. Each voice keeps its own phase, including
        // voices outside the current layout.
        let mut offsets = [0.; 48];
        let active = &mut offsets[..layout.count];
        for ((&(start, phase, step), sweep), offset) in
            taps.iter().zip(&mut self.phase).zip(&mut *active)
        {
            *offset = start + layout.depth * (*sweep + phase).sin();
            advance_phase(sweep, step);
        }
        for &offset in &*active {
            delay.add(&mut sum, offset);
        }
        sum.map(|x| x / layout.volume)
    }
}

#[derive(Debug, Default)]
struct State {
    delay: ChorusLine<SPAN>,
    voices: [Voices; 2],
    fade: ramp::Crossfade<Layout>,
    controls: ramp::Control,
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
        let [voices, fullness, brighten, _] = *params;
        let scale = 1.;
        let speed = (0.4 + f64::from(fullness / 12.0)).powf(10.0);
        let count = (f64::from(voices) * 46.0 + 2.9).floor();
        let layout = Layout {
            count: count as usize,
            speed: speed / scale,
            depth: 0.002 / speed,
            volume: 4. * count.sqrt(),
        };
        for (l, r) in left.iter_mut().zip(right) {
            let tone = self.controls.at_rate(f64::from(brighten), rate);
            let dry = self.noise.float_history_input(*l, *r);
            let direct = self.delay.record(dry, tone, scale);
            let echo = self
                .fade
                .render_with(layout, rate, &mut self.voices, |layout, voices| {
                    voices.read(layout, &self.delay, direct)
                });
            [*l, *r] = self.noise.output(echo, precision);
        }
    }
}
