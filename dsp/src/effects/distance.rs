//! Distance · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Distance",
    "rsdist",
    &[
        Parameter::new("Distance", 0.0)
            .linear(0.0, 2.0)
            .unit("miles"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    lastclamp_l: f64,
    clamp_l: f64,
    change_l: f64,
    thirdresult_l: f64,
    prevresult_l: f64,
    last_l: f64,
    lastclamp_r: f64,
    clamp_r: f64,
    change_r: f64,
    thirdresult_r: f64,
    prevresult_r: f64,
    last_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_distance, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut softslew = f64::powf(f64::from(control_distance) * 2.0, 3.0) * 12.0 + 0.6;
        softslew *= overallscale;
        let filtercorrect: f64 = softslew / 2.0;
        let thirdfilter: f64 = softslew / 3.0;
        let levelcorrect: f64 = 1.0 + softslew / 6.0;
        let mut postfilter: f64;
        let wet = f64::from(control_dry_wet);
        let dry: f64 = 1.0 - wet;
        let mut bridgerectifier: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l *= softslew;
            self.lastclamp_l = self.clamp_l;
            self.clamp_l = input_sample_l - self.last_l;
            self.change_l = f64::abs(self.clamp_l - self.lastclamp_l);
            postfilter = self.change_l;
            postfilter += filtercorrect;
            if self.change_l > 1.5707963267949 {
                self.change_l = 1.5707963267949;
            }
            bridgerectifier = 1.0 - f64::sin(self.change_l);
            if bridgerectifier < 0.0 {
                bridgerectifier = 0.0;
            }
            input_sample_l = self.last_l + self.clamp_l * bridgerectifier;
            self.last_l = input_sample_l;
            input_sample_l /= softslew;
            input_sample_l += self.thirdresult_l * thirdfilter;
            input_sample_l /= thirdfilter + 1.0;
            input_sample_l += self.prevresult_l * postfilter;
            input_sample_l /= postfilter + 1.0;
            self.thirdresult_l = self.prevresult_l;
            self.prevresult_l = input_sample_l;
            input_sample_l *= levelcorrect;
            input_sample_r *= softslew;
            self.lastclamp_r = self.clamp_r;
            self.clamp_r = input_sample_r - self.last_r;
            self.change_r = f64::abs(self.clamp_r - self.lastclamp_r);
            postfilter = self.change_r;
            postfilter += filtercorrect;
            if self.change_r > 1.5707963267949 {
                self.change_r = 1.5707963267949;
            }
            bridgerectifier = 1.0 - f64::sin(self.change_r);
            if bridgerectifier < 0.0 {
                bridgerectifier = 0.0;
            }
            input_sample_r = self.last_r + self.clamp_r * bridgerectifier;
            self.last_r = input_sample_r;
            input_sample_r /= softslew;
            input_sample_r += self.thirdresult_r * thirdfilter;
            input_sample_r /= thirdfilter + 1.0;
            input_sample_r += self.prevresult_r * postfilter;
            input_sample_r /= postfilter + 1.0;
            self.thirdresult_r = self.prevresult_r;
            self.prevresult_r = input_sample_r;
            input_sample_r *= levelcorrect;
            if wet < 1.0 {
                input_sample_l = dry_sample_l * dry + input_sample_l * wet;
                input_sample_r = dry_sample_r * dry + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
