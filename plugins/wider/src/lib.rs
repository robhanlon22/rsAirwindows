//! Wider · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;
mod taps;
use taps::TapGrid;

use airwindows_dsp::{Kernel, Precision, clip, delay::History, noise, routing};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,3>, metadata::METADATA);

#[derive(Default)]
struct State {
    delay: History<[f64; 1], 64>,
    grid: TapGrid,
    noise: noise::Stereo,
}
fn shape(sample: f64, drive: f64) -> f64 {
    if drive == 0.0 {
        return sample;
    }
    let angle = (sample.abs() * clip::SINE_LIMIT).min(clip::SINE_LIMIT);
    let shaped = if drive > 0.0 {
        angle.sin()
    } else {
        1.0 - angle.cos()
    };
    let mix = drive.abs();
    if sample > 0.0 {
        sample * (1.0 - mix) + shaped * mix
    } else {
        sample * (1.0 - mix) - shaped * mix
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [width, center, wet] = params.map(f64::from);
        let side_drive = width * 2.0 - 1.0;
        let mid_drive = center * 2.0 - 1.0;
        // Raising the difference to an even power always delays the side.
        // Maximum delay at 192 kHz is under 44 frames.
        let offset = ((side_drive - mid_drive) / 2.).sin().powf(4.) * 20.;
        self.grid.prepare(rate);
        let wet = wet * 0.5;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let [mid, side] = routing::sum_difference(input);
            let mid = shape(mid, mid_drive);
            self.delay.push([shape(side, side_drive)]);
            let side = self.grid.blend(offset, |age| self.delay.at(age)[0]);
            let frame = [
                input[0] * (1.0 - wet) + (mid + side) * wet,
                input[1] * (1.0 - wet) + (mid - side) * wet,
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn a_zero_side_delay_keeps_the_recording_ready_for_an_instant_read() {
    // Bypass the control ramps and inspect the first delayed frame,
    // including the taps written at the equal Width/Center endpoint.
    let start = |center| {
        let mut fx = State::default();
        fx.render(
            Precision::Double,
            44100.,
            &[1., center, 1.],
            &mut [0.125; 64],
            &mut [-0.125; 64],
        );
        let mut left = [0.; 64];
        let mut right = left;
        fx.render(
            Precision::Double,
            44100.,
            &[1., 0., 1.],
            &mut left,
            &mut right,
        );
        [left, right]
    };
    let steady = start(0.);
    assert!(steady[0][0] > 0.1);
    assert_eq!(start(1.), steady);
}
