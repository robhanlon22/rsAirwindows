//! Acceleration · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Acceleration",
    "rsacel",
    &[
        Parameter::new("Limit", 0.32),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    ata_last_out_l: f64,
    s1_l: f64,
    s2_l: f64,
    s3_l: f64,
    o1_l: f64,
    o2_l: f64,
    o3_l: f64,
    m1_l: f64,
    m2_l: f64,
    ata_last_out_r: f64,
    s1_r: f64,
    s2_r: f64,
    s3_r: f64,
    o1_r: f64,
    o2_r: f64,
    o3_r: f64,
    m1_r: f64,
    m2_r: f64,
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
        let &[control_limit, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let intensity = f64::powf(f64::from(control_limit), 3.0) * (32.0 / overallscale);
        let wet = f64::from(control_dry_wet);
        let mut sense_l: f64;
        let mut smooth_l: f64;
        let mut sense_r: f64;
        let mut smooth_r: f64;
        let mut accumulator_sample: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            self.s3_l = self.s2_l;
            self.s2_l = self.s1_l;
            self.s1_l = input_sample_l;
            smooth_l = (self.s3_l + self.s2_l + self.s1_l) / 3.0;
            self.m1_l = (self.s1_l - self.s2_l) * ((self.s1_l - self.s2_l) / 1.3);
            self.m2_l = (self.s2_l - self.s3_l) * ((self.s1_l - self.s2_l) / 1.3);
            sense_l = f64::abs(self.m1_l - self.m2_l);
            sense_l *= intensity * intensity;
            self.o3_l = self.o2_l;
            self.o2_l = self.o1_l;
            self.o1_l = sense_l;
            if self.o2_l > sense_l {
                sense_l = self.o2_l;
            }
            if self.o3_l > sense_l {
                sense_l = self.o3_l;
            }
            self.s3_r = self.s2_r;
            self.s2_r = self.s1_r;
            self.s1_r = input_sample_r;
            smooth_r = (self.s3_r + self.s2_r + self.s1_r) / 3.0;
            self.m1_r = (self.s1_r - self.s2_r) * ((self.s1_r - self.s2_r) / 1.3);
            self.m2_r = (self.s2_r - self.s3_r) * ((self.s1_r - self.s2_r) / 1.3);
            sense_r = f64::abs(self.m1_r - self.m2_r);
            sense_r *= intensity * intensity;
            self.o3_r = self.o2_r;
            self.o2_r = self.o1_r;
            self.o1_r = sense_r;
            if self.o2_r > sense_r {
                sense_r = self.o2_r;
            }
            if self.o3_r > sense_r {
                sense_r = self.o3_r;
            }
            if sense_l > 1.0 {
                sense_l = 1.0;
            }
            if sense_r > 1.0 {
                sense_r = 1.0;
            }
            input_sample_l *= 1.0 - sense_l;
            input_sample_r *= 1.0 - sense_r;
            input_sample_l += smooth_l * sense_l;
            input_sample_r += smooth_r * sense_r;
            sense_l /= 2.0;
            sense_r /= 2.0;
            accumulator_sample = self.ata_last_out_l * sense_l + input_sample_l * (1.0 - sense_l);
            self.ata_last_out_l = input_sample_l;
            input_sample_l = accumulator_sample;
            accumulator_sample = self.ata_last_out_r * sense_r + input_sample_r * (1.0 - sense_r);
            self.ata_last_out_r = input_sample_r;
            input_sample_r = accumulator_sample;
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
