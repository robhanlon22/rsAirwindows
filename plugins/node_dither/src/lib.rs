//! NodeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Menu, Parameter, Precision, buffer, math, noise, quantize,
};

const MODES: Menu = Menu::new(&["Out", "In"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "NodeDither",
    "rsnode",
    &[
        Parameter::new("Node", 0.04)
            .curve(|x| f64::from((x as f32 * 100.0).floor()))
            .unit("samples"),
        Parameter::new("Phase", 0.0).menu(MODES),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    cursor: usize,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 5000),
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 5000),
            cursor: 0,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_node, control_phase] = params;
        let overallscale = math::scale(sample_rate);

        let offset = ((f64::from(control_node * 100.0) * overallscale) as usize).clamp(1, 2440);
        let in_phase = MODES.index(control_phase) == 1;
        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            *l = quantize(
                x,
                self.noise.left,
                &mut self.d_l,
                self.cursor,
                offset,
                in_phase,
            );
            *r = quantize(
                y,
                self.noise.right,
                &mut self.d_r,
                self.cursor,
                offset,
                in_phase,
            );
            self.cursor = self.cursor.checked_sub(1).unwrap_or(SPAN);
            self.noise.advance();
        }
    }
}

const SPAN: usize = 2450;

fn quantize(
    input: f64,
    seed: u32,
    history: &mut [f64],
    cursor: usize,
    offset: usize,
    in_phase: bool,
) -> f64 {
    use quantize::HD;
    let draw = f64::from(seed) / noise::UINT_MAX;
    let delayed = history[cursor + offset];
    history[cursor] = draw;
    history[cursor + SPAN] = draw;
    let scaled = input * HD + draw;
    let dithered = if in_phase {
        scaled - 1.0 + delayed
    } else {
        scaled - delayed
    };
    dithered.floor() / HD
}
