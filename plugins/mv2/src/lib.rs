//! MV2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, noise, reverb::mv::Cascade};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    cascade: Cascade,
    noise: noise::Stereo,
    interpolation: airwindows_dsp::resample::Interpolator,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.cascade.reset();
        self.noise = noise::Stereo::default();
        self.interpolation = airwindows_dsp::resample::Interpolator::default();
    }

    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.interpolation
            .configure(airwindows_dsp::math::scale(sample_rate));
        let ticks = self.interpolation.updates(left.len()).count();
        let settings = self.cascade.prepare(params, ticks);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                self.interpolation.push(
                    self.cascade
                        .process([*l, *r].map(noise::flush_tiny), &settings),
                );
            }
            let wet = self.interpolation.frame();
            let mixed = airwindows_dsp::math::mix(dry, wet, settings.wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

#[test]
fn the_dry_noise_floor_cannot_reach_the_feedback_loop() {
    let mut state = State::default();
    let mut left = [0.; 128];
    let mut right = left;
    state.render(
        airwindows_dsp::Precision::Double,
        44_100.,
        &[0., 0.5, 1., 1., 1.],
        &mut left,
        &mut right,
    );
    assert_eq!(left, [0.; 128]);
    assert_eq!(right, [0.; 128]);
}
