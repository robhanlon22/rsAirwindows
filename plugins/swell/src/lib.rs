//! Swell · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::Aligned, math, noise};

type Smoothed = airwindows_dsp::ramp::Continuous<State, 3, 0b100>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    clock: Aligned<5, 3>,
    swell_l: f64,
    swell_r: f64,
    louder_l: bool,
    louder_r: bool,
}

impl Kernel<3> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            noise: Default::default(),
            clock: Aligned::prepared(c),
            swell_l: Default::default(),
            swell_r: Default::default(),
            louder_l: Default::default(),
            louder_r: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.clock.reset();
        self.noise = Default::default();
        self.swell_l = 0.;
        self.swell_r = 0.;
        self.louder_l = false;
        self.louder_r = false;
    }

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
            let (dry, [gl, gr, mix]) = self.clock.frame(
                dry,
                sample_rate,
                [threshold_on, threshold_off, speed_on, speed_off, wet],
                |[input_sample_l, input_sample_r],
                 [threshold_on, threshold_off, speed_on, speed_off, wet]| {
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
                    [self.swell_l, self.swell_r, wet]
                },
            );
            let input_sample_l = dry[0] * gl;
            let input_sample_r = dry[1] * gr;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], mix);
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
