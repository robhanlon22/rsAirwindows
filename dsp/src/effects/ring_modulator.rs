//! RingModulator · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
    noise: crate::noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freq, control_freq1, control_soar, control_dry_wet] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.inc_la = self.inc_lb;
        self.inc_lb = f64::powf(f64::from(control_freq), 5.0) / overallscale;
        self.inc_ra = self.inc_rb;
        self.inc_rb = f64::powf(f64::from(control_freq1), 5.0) / overallscale;
        let soar: f64 = 0.3 - f64::from(control_soar) * 0.3;
        let wet = f64::powf(f64::from(control_dry_wet), 2.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let inc_l: f64 = self.inc_la * temp + self.inc_lb * (1.0 - temp);
            let inc_r: f64 = self.inc_ra * temp + self.inc_rb * (1.0 - temp);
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
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
