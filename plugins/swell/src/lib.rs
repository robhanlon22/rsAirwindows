//! Swell · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::Sidechain, math, noise};

type Smoothed = airwindows_dsp::ramp::Continuous<State, 3, 0b100>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    clock: Sidechain<4>,
    previous: [f64; 2],
    swell_l: f64,
    swell_r: f64,
    louder_l: bool,
    louder_r: bool,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresh, control_swell, control_dry_wet] = params;
        let threshold_on = f64::powf(f64::from(control_thresh), 2.0) * f64::from(control_swell);
        let speed_on = f64::powf(f64::from(control_swell), 2.0) * 0.001;
        let threshold_off: f64 = threshold_on * f64::from(control_swell);
        let speed_off: f64 = f64::from(control_swell.sin()) * 0.01;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            if let Some((
                [input_sample_l, input_sample_r],
                [threshold_on, threshold_off, speed_on, speed_off],
            )) = self.clock.input(
                dry,
                sample_rate,
                [threshold_on, threshold_off, speed_on, speed_off],
            ) {
                self.previous = [self.swell_l, self.swell_r];
                if f64::abs(input_sample_l) > threshold_on && !self.louder_l {
                    self.louder_l = true;
                }
                if f64::abs(input_sample_l) < threshold_off && self.louder_l {
                    self.louder_l = false;
                }
                if self.louder_l {
                    self.swell_l = self.swell_l * (1.0 - speed_on) + speed_on;
                } else {
                    self.swell_l = noise::flush_tiny(self.swell_l * (1.0 - speed_off));
                }
                if f64::abs(input_sample_r) > threshold_on && !self.louder_r {
                    self.louder_r = true;
                }
                if f64::abs(input_sample_r) < threshold_off && self.louder_r {
                    self.louder_r = false;
                }
                if self.louder_r {
                    self.swell_r = self.swell_r * (1.0 - speed_on) + speed_on;
                } else {
                    self.swell_r = noise::flush_tiny(self.swell_r * (1.0 - speed_off));
                }
            }
            let input_sample_l = dry[0] * self.clock.interpolate([self.previous[0], self.swell_l]);
            let input_sample_r = dry[1] * self.clock.interpolate([self.previous[1], self.swell_r]);
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}

#[test]
fn closed_envelopes_reach_zero_before_reopening() {
    let mut state = State::default();
    let controls = [0.9, 0.5, 1.];
    state.render(
        Precision::Double,
        48000.,
        &controls,
        &mut [0.8; 1024],
        &mut [-0.8; 1024],
    );
    for _ in 0..256 {
        state.render(
            Precision::Double,
            48000.,
            &controls,
            &mut [0.; 1024],
            &mut [0.; 1024],
        );
    }
    let mut l = [0.125; 1024];
    let mut r = [-0.125; 1024];
    state.render(Precision::Double, 48000., &controls, &mut l, &mut r);
    assert!(l.into_iter().chain(r).all(|x| x == 0.));
    state.render(
        Precision::Double,
        48000.,
        &controls,
        &mut [0.8; 1024],
        &mut [-0.8; 1024],
    );
    assert!(state.swell_l > 0.2 && state.swell_r > 0.2);
}
