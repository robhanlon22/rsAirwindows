//! Discontapeity · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, clip, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Discontapeity", "rsdctp", &[Parameter::new("More", 0.0)]);

const DSC_BUF: i32 = 256;
#[derive(Debug)]
struct State {
    left_delay: Box<[f64]>,
    left_position: f64,
    left_cursor: i32,
    right_delay: Box<[f64]>,
    right_position: f64,
    right_cursor: i32,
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
            left_delay: buffer(old.as_deref_mut().map(|s| &mut s.left_delay), 0.0, 261),
            left_position: 0.0,
            left_cursor: 1,
            right_delay: buffer(old.map(|s| &mut s.right_delay), 0.0, 261),
            right_position: 0.0,
            right_cursor: 1,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_more] = params;
        let overallscale = math::scale(sample_rate);
        let more_discontinuity: f64 = f64::max(
            f64::powf(f64::from(control_more) * 0.42, 3.0) * overallscale,
            1e-05,
        );
        let more_tape_hack = f64::from(control_more) * 1.4152481 + 1.2;
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let delayed = [
                read(
                    &mut self.left_delay,
                    &mut self.left_cursor,
                    &mut self.left_position,
                    a * more_discontinuity,
                ),
                read(
                    &mut self.right_delay,
                    &mut self.right_cursor,
                    &mut self.right_position,
                    b * more_discontinuity,
                ),
            ];
            let output = delayed
                .map(|x| clip::soft_saturate(x / more_discontinuity * more_tape_hack) * 0.9239);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

fn read(history: &mut [f64], cursor: &mut i32, position: &mut f64, x: f64) -> f64 {
    history[*cursor as usize] = x;
    *position = (*position * 0.5 + (x * (x * 0.25 - 0.5) * 0.5).abs()).min(1.0);
    let delay = *position * f64::from(DSC_BUF);
    let first = (*cursor - delay.floor() as i32).rem_euclid(DSC_BUF);
    let second = (first - 1).rem_euclid(DSC_BUF);
    *cursor = (*cursor + 1) % DSC_BUF;
    history[first as usize] * (1.0 - delay.fract()) + history[second as usize] * delay.fract()
}
