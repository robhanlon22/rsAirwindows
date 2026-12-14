//! TapeHack2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeHack2",
    "rstha2",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    avg32_l: [f64; 33],
    avg32_r: [f64; 33],
    avg16_l: [f64; 17],
    avg16_r: [f64; 17],
    avg8_l: [f64; 9],
    avg8_r: [f64; 9],
    avg4_l: [f64; 5],
    avg4_r: [f64; 5],
    avg2_l: [f64; 3],
    avg2_r: [f64; 3],
    post32_l: [f64; 33],
    post32_r: [f64; 33],
    post16_l: [f64; 17],
    post16_r: [f64; 17],
    post8_l: [f64; 9],
    post8_r: [f64; 9],
    post4_l: [f64; 5],
    post4_r: [f64; 5],
    post2_l: [f64; 3],
    post2_r: [f64; 3],
    last_dark_l: f64,
    last_dark_r: f64,
    avg_pos: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            avg32_l: [0.0; 33],
            avg32_r: [0.0; 33],
            avg16_l: [0.0; 17],
            avg16_r: [0.0; 17],
            avg8_l: [0.0; 9],
            avg8_r: [0.0; 9],
            avg4_l: [0.0; 5],
            avg4_r: [0.0; 5],
            avg2_l: [0.0; 3],
            avg2_r: [0.0; 3],
            post32_l: [0.0; 33],
            post32_r: [0.0; 33],
            post16_l: [0.0; 17],
            post16_r: [0.0; 17],
            post8_l: [0.0; 9],
            post8_r: [0.0; 9],
            post4_l: [0.0; 5],
            post4_r: [0.0; 5],
            post2_l: [0.0; 3],
            post2_r: [0.0; 3],
            last_dark_l: 0.0,
            last_dark_r: 0.0,
            avg_pos: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale * 2.0) as i32;
        spacing = spacing.clamp(2, 32);
        let input_gain = f64::from(control_input) * 10.0;
        let output_gain = f64::from(control_output) * 0.9239;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= input_gain;
            input_sample_r *= input_gain;
            let mut dark_sample_l: f64 = input_sample_l;
            let mut dark_sample_r: f64 = input_sample_r;
            if self.avg_pos > 31 {
                self.avg_pos = 0;
            }
            if spacing > 31 {
                self.avg32_l[self.avg_pos as usize] = dark_sample_l;
                self.avg32_r[self.avg_pos as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..32 {
                    dark_sample_l += self.avg32_l[x as usize];
                    dark_sample_r += self.avg32_r[x as usize];
                }
                dark_sample_l /= 32.0;
                dark_sample_r /= 32.0;
            }
            if spacing > 15 {
                self.avg16_l[(self.avg_pos % 16) as usize] = dark_sample_l;
                self.avg16_r[(self.avg_pos % 16) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..16 {
                    dark_sample_l += self.avg16_l[x as usize];
                    dark_sample_r += self.avg16_r[x as usize];
                }
                dark_sample_l /= 16.0;
                dark_sample_r /= 16.0;
            }
            if spacing > 7 {
                self.avg8_l[(self.avg_pos % 8) as usize] = dark_sample_l;
                self.avg8_r[(self.avg_pos % 8) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..8 {
                    dark_sample_l += self.avg8_l[x as usize];
                    dark_sample_r += self.avg8_r[x as usize];
                }
                dark_sample_l /= 8.0;
                dark_sample_r /= 8.0;
            }
            if spacing > 3 {
                self.avg4_l[(self.avg_pos % 4) as usize] = dark_sample_l;
                self.avg4_r[(self.avg_pos % 4) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..4 {
                    dark_sample_l += self.avg4_l[x as usize];
                    dark_sample_r += self.avg4_r[x as usize];
                }
                dark_sample_l /= 4.0;
                dark_sample_r /= 4.0;
            }
            if spacing > 1 {
                self.avg2_l[(self.avg_pos % 2) as usize] = dark_sample_l;
                self.avg2_r[(self.avg_pos % 2) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..2 {
                    dark_sample_l += self.avg2_l[x as usize];
                    dark_sample_r += self.avg2_r[x as usize];
                }
                dark_sample_l /= 2.0;
                dark_sample_r /= 2.0;
            }
            let mut avg_slew_l: f64 = f64::min(
                f64::abs(self.last_dark_l - input_sample_l) * 0.12 * overallscale,
                1.0,
            );
            avg_slew_l = 1.0 - (1.0 - avg_slew_l * 1.0 - avg_slew_l);
            input_sample_l = input_sample_l * (1.0 - avg_slew_l) + dark_sample_l * avg_slew_l;
            self.last_dark_l = dark_sample_l;
            let mut avg_slew_r: f64 = f64::min(
                f64::abs(self.last_dark_r - input_sample_r) * 0.12 * overallscale,
                1.0,
            );
            avg_slew_r = 1.0 - (1.0 - avg_slew_r * 1.0 - avg_slew_r);
            input_sample_r = input_sample_r * (1.0 - avg_slew_r) + dark_sample_r * avg_slew_r;
            self.last_dark_r = dark_sample_r;
            input_sample_l = input_sample_l.clamp(-2.305929007734908, 2.305929007734908);
            let mut addtwo: f64 = input_sample_l * input_sample_l;
            let mut empower: f64 = input_sample_l * addtwo;
            input_sample_l -= empower / 6.0;
            empower *= addtwo;
            input_sample_l += empower / 69.0;
            empower *= addtwo;
            input_sample_l -= empower / 2530.08;
            empower *= addtwo;
            input_sample_l += empower / 224985.6;
            empower *= addtwo;
            input_sample_l -= empower / f64::from(9979200.0f32);
            input_sample_r = input_sample_r.clamp(-2.305929007734908, 2.305929007734908);
            addtwo = input_sample_r * input_sample_r;
            empower = input_sample_r * addtwo;
            input_sample_r -= empower / 6.0;
            empower *= addtwo;
            input_sample_r += empower / 69.0;
            empower *= addtwo;
            input_sample_r -= empower / 2530.08;
            empower *= addtwo;
            input_sample_r += empower / 224985.6;
            empower *= addtwo;
            input_sample_r -= empower / f64::from(9979200.0f32);
            dark_sample_l = input_sample_l;
            dark_sample_r = input_sample_r;
            if self.avg_pos > 31 {
                self.avg_pos = 0;
            }
            if spacing > 31 {
                self.post32_l[self.avg_pos as usize] = dark_sample_l;
                self.post32_r[self.avg_pos as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..32 {
                    dark_sample_l += self.post32_l[x as usize];
                    dark_sample_r += self.post32_r[x as usize];
                }
                dark_sample_l /= 32.0;
                dark_sample_r /= 32.0;
            }
            if spacing > 15 {
                self.post16_l[(self.avg_pos % 16) as usize] = dark_sample_l;
                self.post16_r[(self.avg_pos % 16) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..16 {
                    dark_sample_l += self.post16_l[x as usize];
                    dark_sample_r += self.post16_r[x as usize];
                }
                dark_sample_l /= 16.0;
                dark_sample_r /= 16.0;
            }
            if spacing > 7 {
                self.post8_l[(self.avg_pos % 8) as usize] = dark_sample_l;
                self.post8_r[(self.avg_pos % 8) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..8 {
                    dark_sample_l += self.post8_l[x as usize];
                    dark_sample_r += self.post8_r[x as usize];
                }
                dark_sample_l /= 8.0;
                dark_sample_r /= 8.0;
            }
            if spacing > 3 {
                self.post4_l[(self.avg_pos % 4) as usize] = dark_sample_l;
                self.post4_r[(self.avg_pos % 4) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..4 {
                    dark_sample_l += self.post4_l[x as usize];
                    dark_sample_r += self.post4_r[x as usize];
                }
                dark_sample_l /= 4.0;
                dark_sample_r /= 4.0;
            }
            if spacing > 1 {
                self.post2_l[(self.avg_pos % 2) as usize] = dark_sample_l;
                self.post2_r[(self.avg_pos % 2) as usize] = dark_sample_r;
                dark_sample_l = 0.0;
                dark_sample_r = 0.0;
                for x in 0i32..2 {
                    dark_sample_l += self.post2_l[x as usize];
                    dark_sample_r += self.post2_r[x as usize];
                }
                dark_sample_l /= 2.0;
                dark_sample_r /= 2.0;
            }
            self.avg_pos += 1;
            input_sample_l = input_sample_l * (1.0 - avg_slew_l) + dark_sample_l * avg_slew_l;
            input_sample_r = input_sample_r * (1.0 - avg_slew_r) + dark_sample_r * avg_slew_r;
            input_sample_l = input_sample_l * output_gain * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * output_gain * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
