//! PurestDualPan · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestDualPan",
    "rspdpn",
    &[
        Parameter::new("L Vol", 0.5),
        Parameter::new("L Pan", 0.0),
        Parameter::new("R Vol", 0.5),
        Parameter::new("R Pan", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    gain_la: f64,
    gain_lb: f64,
    gain_ra: f64,
    gain_rb: f64,
    pan_la: f64,
    pan_lb: f64,
    pan_ra: f64,
    pan_rb: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            gain_la: 0.0,
            gain_lb: 0.5,
            gain_ra: 0.0,
            gain_rb: 0.0,
            pan_la: 0.0,
            pan_lb: 0.0,
            pan_ra: 0.0,
            pan_rb: 0.0,
            noise: noise::Stereo::default(),
        };
        state.gain_la = state.gain_lb;
        state.pan_lb = 0.0;
        state.pan_la = state.pan_lb;
        state.gain_rb = 0.5;
        state.gain_ra = state.gain_rb;
        state.pan_rb = 1.0;
        state.pan_ra = state.pan_rb;
        state
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_l_vol, control_l_pan, control_r_vol, control_r_pan] = params;
        self.gain_la = self.gain_lb;
        self.gain_lb = f64::from(control_l_vol);
        self.pan_la = self.pan_lb;
        self.pan_lb = f64::from(control_l_pan);
        self.gain_ra = self.gain_rb;
        self.gain_rb = f64::from(control_r_vol);
        self.pan_ra = self.pan_rb;
        self.pan_rb = f64::from(control_r_pan);
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut lpan_r: f64 = (ramp.between(self.pan_la, self.pan_lb)) * 1.57079633;
            let mut lpan_l: f64 = 1.57079633 - lpan_r;
            lpan_r = f64::sin(lpan_r);
            lpan_l = f64::sin(lpan_l);
            let mut gain_l: f64 = (ramp.between(self.gain_la, self.gain_lb)) * 2.0;
            gain_l = f64::powf(gain_l, gain_l + 0.6180339887498949);
            let mut rpan_r: f64 = (ramp.between(self.pan_ra, self.pan_rb)) * 1.57079633;
            let mut rpan_l: f64 = 1.57079633 - rpan_r;
            rpan_r = f64::sin(rpan_r);
            rpan_l = f64::sin(rpan_l);
            let mut gain_r: f64 = (ramp.between(self.gain_ra, self.gain_rb)) * 2.0;
            gain_r = f64::powf(gain_r, gain_r + 0.6180339887498949);
            let lout_l: f64 = lpan_l * gain_l * input_sample_l;
            let lout_r: f64 = lpan_r * gain_l * input_sample_l;
            let rout_l: f64 = rpan_l * gain_r * input_sample_r;
            let rout_r: f64 = rpan_r * gain_r * input_sample_r;
            input_sample_l = lout_l + rout_l;
            input_sample_r = lout_r + rout_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
