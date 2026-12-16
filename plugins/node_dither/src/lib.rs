//! NodeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Menu, Parameter, Precision, delay::History, math, noise, quantize,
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

// Maximum Node at 192 kHz reaches 435 samples back.
const HISTORY: usize = 512;

#[derive(Debug, Default)]
struct State {
    draws: History<[f64; 2], HISTORY>,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.draws.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[node, phase] = params;
        let offset =
            ((f64::from(node * 100.0) * math::scale(sample_rate)) as usize).clamp(1, HISTORY - 1);
        let in_phase = MODES.index(phase) == 1;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let draws =
                [self.noise.left, self.noise.right].map(|seed| f64::from(seed) / noise::UINT_MAX);
            self.draws.push(draws);
            let delayed = self.draws.at(offset);
            [*l, *r] =
                std::array::from_fn(|ch| quantize(input[ch], draws[ch], delayed[ch], in_phase));
            self.noise.advance();
        }
    }
}

fn quantize(input: f64, draw: f64, delayed: f64, in_phase: bool) -> f64 {
    use quantize::HD;
    let scaled = input * HD + draw;
    let dithered = if in_phase {
        scaled - 1.0 + delayed
    } else {
        scaled - delayed
    };
    dithered.floor() / HD
}
