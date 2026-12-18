//! DitherFloat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_offset, control_dither] = params;
        let offset = 2.0_f64.powi((control_offset * 32.0) as i32) - 1.0;
        let blend = f64::from(control_dither);
        for (l, r) in left.iter_mut().zip(right) {
            self.noise.advance();
            *l = round_at_offset(*l, offset, blend, self.noise.left);
            *r = round_at_offset(*r, offset, blend, self.noise.right);
        }
    }
}

fn round_at_offset(input: f64, offset: f64, blend: f64, seed: u32) -> f64 {
    let shifted = input + offset;
    let dither = f64::from(seed) * 3.4e-36 * noise::float_dither_scale(shifted) * blend;
    let rounded = (shifted + dither) as f32;
    if rounded.is_finite() {
        f64::from(rounded) - offset
    } else if shifted.abs() <= f64::from(f32::MAX) {
        // The unsigned draw can add more than one float step. A finite
        // neighbour of MAX must not disappear when it rounds upward.
        f64::from(f32::MAX) - offset
    } else {
        0.
    }
}

#[test]
fn dither_tracks_the_shifted_float() {
    let seed = u32::MAX;
    assert_eq!(round_at_offset(0., 0., 1., seed), 0.);
    assert_eq!(round_at_offset(-1., 1., 1., seed), -1.);
    // Nonzero offsets intentionally expose the coarser step.
    assert!(round_at_offset(0., 4294967295., 1., seed) > 1.);
}

#[test]
fn dither_keeps_the_last_representable_step_finite() {
    let top = f64::from(f32::MAX);
    let near = top - 9. * 2_f64.powi(100);
    assert_eq!(near as f32, f32::MAX.next_down());
    assert_eq!(round_at_offset(near, 0., 1., 4_242_376_622), top);
    assert_eq!(
        round_at_offset(-near, 0., 1., 0),
        -f64::from(f32::MAX.next_down())
    );
    assert_eq!(round_at_offset(f64::MAX, 0., 1., 1), 0.);
}
