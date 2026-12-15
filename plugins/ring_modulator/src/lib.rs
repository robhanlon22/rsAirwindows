//! RingModulator · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "RingModulator",
    "rsrmod",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Freq", 0.5),
        Parameter::new("Soar", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    sine_pos_l: f64,
    sine_pos_r: f64,
    inc_la: f64,
    inc_lb: f64,
    inc_ra: f64,
    inc_rb: f64,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freq, control_freq1, control_soar, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        self.inc_la = self.inc_lb;
        self.inc_lb = f64::powf(f64::from(control_freq), 5.0) / overallscale;
        self.inc_ra = self.inc_rb;
        self.inc_rb = f64::powf(f64::from(control_freq1), 5.0) / overallscale;
        let soar: f64 = 0.3 - f64::from(control_soar) * 0.3;
        let wet = f64::powf(f64::from(control_dry_wet), 2.0);
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            let inc_l: f64 = ramp.between(self.inc_la, self.inc_lb);
            let inc_r: f64 = ramp.between(self.inc_ra, self.inc_rb);
            self.sine_pos_l += inc_l;
            if self.sine_pos_l > 6.283185307179586 {
                self.sine_pos_l -= 6.283185307179586;
            }
            let sin_result_l = f64::sin(self.sine_pos_l);
            self.sine_pos_r += inc_r;
            if self.sine_pos_r > 6.283185307179586 {
                self.sine_pos_r -= 6.283185307179586;
            }
            let sin_result_r = f64::sin(self.sine_pos_r);
            let mut out: f64 = 0.0;
            let mut sn_m = f64::abs(sin_result_l) + soar * soar;
            let mut in_m = f64::abs(input_sample_l);
            if in_m < sn_m {
                in_m = f64::abs(sin_result_l);
                sn_m = f64::abs(input_sample_l) + soar * soar;
            }
            if input_sample_l > 0.0 && sin_result_l > 0.0 {
                out = f64::max(f64::sqrt(in_m / sn_m) * sn_m - soar, 0.0);
            }
            if input_sample_l < 0.0 && sin_result_l > 0.0 {
                out = f64::min(-f64::sqrt(in_m / sn_m) * sn_m + soar, 0.0);
            }
            if input_sample_l > 0.0 && sin_result_l < 0.0 {
                out = f64::min(-f64::sqrt(in_m / sn_m) * sn_m + soar, 0.0);
            }
            if input_sample_l < 0.0 && sin_result_l < 0.0 {
                out = f64::max(f64::sqrt(in_m / sn_m) * sn_m - soar, 0.0);
            }
            input_sample_l = out;
            out = 0.0;
            sn_m = f64::abs(sin_result_r) + soar * soar;
            in_m = f64::abs(input_sample_r);
            if in_m < sn_m {
                in_m = f64::abs(sin_result_r);
                sn_m = f64::abs(input_sample_r) + soar * soar;
            }
            if input_sample_r > 0.0 && sin_result_r > 0.0 {
                out = f64::max(f64::sqrt(in_m / sn_m) * sn_m - soar, 0.0);
            }
            if input_sample_r < 0.0 && sin_result_r > 0.0 {
                out = f64::min(-f64::sqrt(in_m / sn_m) * sn_m + soar, 0.0);
            }
            if input_sample_r > 0.0 && sin_result_r < 0.0 {
                out = f64::min(-f64::sqrt(in_m / sn_m) * sn_m + soar, 0.0);
            }
            if input_sample_r < 0.0 && sin_result_r < 0.0 {
                out = f64::max(f64::sqrt(in_m / sn_m) * sn_m - soar, 0.0);
            }
            input_sample_r = out;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
