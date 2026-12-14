//! XHighpass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "XHighpass",
    "rsxhip",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Freq", 1.0),
        Parameter::new("Nuke", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    biquad: [f64; 15],
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    biquad_c: [f64; 15],
    biquad_d: [f64; 15],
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
        let &[control_gain, control_freq, control_nuke, control_dry_wet] = params;
        let gain = f64::powf(f64::from(control_gain) + 0.5, 4.0);
        self.biquad_a[0] = f64::powf(f64::from(control_freq), 5.0) * 20000.0 / sample_rate;
        if self.biquad_a[0] < 0.001 {
            self.biquad_a[0] = 0.001;
        }
        let clip_threshold: f64 = 1.0 - f64::from(control_nuke * control_freq.sqrt());
        let k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let norm: f64 = 1.0 / (1.0 + k / 0.7071 + k * k);
        self.biquad_a[2] = norm;
        self.biquad_a[3] = -2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / 0.7071 + k * k) * norm;
        {
            let mut x: i32 = 0;
            while x < 7 {
                self.biquad[x as usize] = {
                    self.biquad_d[x as usize] = {
                        self.biquad_c[x as usize] = {
                            self.biquad_b[x as usize] = self.biquad_a[x as usize];
                            self.biquad_b[x as usize]
                        };
                        self.biquad_c[x as usize]
                    };
                    self.biquad_d[x as usize]
                };
                x += 1;
            }
        }
        let [a_wet, b_wet, c_wet, d_wet] = crate::math::stage_mix(f64::from(control_nuke));
        let wet = f64::from(control_dry_wet);
        let mut out_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if gain != 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            let mut nuke_level_l: f64;
            let mut nuke_level_r: f64;
            out_sample = self.biquad[2] * input_sample_l
                + self.biquad[3] * self.biquad[7]
                + self.biquad[4] * self.biquad[8]
                - self.biquad[5] * self.biquad[9]
                - self.biquad[6] * self.biquad[10];
            self.biquad[8] = self.biquad[7];
            self.biquad[7] = input_sample_l;
            self.biquad[10] = self.biquad[9];
            if out_sample > clip_threshold {
                out_sample = clip_threshold;
            }
            if out_sample < -clip_threshold {
                out_sample = -clip_threshold;
            }
            nuke_level_l = {
                input_sample_l = {
                    self.biquad[9] = out_sample;
                    self.biquad[9]
                };
                input_sample_l
            };
            out_sample = self.biquad[2] * input_sample_r
                + self.biquad[3] * self.biquad[11]
                + self.biquad[4] * self.biquad[12]
                - self.biquad[5] * self.biquad[13]
                - self.biquad[6] * self.biquad[14];
            self.biquad[12] = self.biquad[11];
            self.biquad[11] = input_sample_r;
            self.biquad[14] = self.biquad[13];
            if out_sample > clip_threshold {
                out_sample = clip_threshold;
            }
            if out_sample < -clip_threshold {
                out_sample = -clip_threshold;
            }
            nuke_level_r = {
                input_sample_r = {
                    self.biquad[13] = out_sample;
                    self.biquad[13]
                };
                input_sample_r
            };
            if a_wet > 0.0 {
                out_sample = self.biquad_a[2] * input_sample_l
                    + self.biquad_a[3] * self.biquad_a[7]
                    + self.biquad_a[4] * self.biquad_a[8]
                    - self.biquad_a[5] * self.biquad_a[9]
                    - self.biquad_a[6] * self.biquad_a[10];
                self.biquad_a[8] = self.biquad_a[7];
                self.biquad_a[7] = input_sample_l;
                self.biquad_a[10] = self.biquad_a[9];
                if out_sample > clip_threshold {
                    out_sample = clip_threshold;
                }
                if out_sample < -clip_threshold {
                    out_sample = -clip_threshold;
                }
                input_sample_l = {
                    self.biquad_a[9] = out_sample;
                    self.biquad_a[9]
                };
                nuke_level_l = {
                    input_sample_l = input_sample_l * a_wet + nuke_level_l * (1.0 - a_wet);
                    input_sample_l
                };
                out_sample = self.biquad_a[2] * input_sample_r
                    + self.biquad_a[3] * self.biquad_a[11]
                    + self.biquad_a[4] * self.biquad_a[12]
                    - self.biquad_a[5] * self.biquad_a[13]
                    - self.biquad_a[6] * self.biquad_a[14];
                self.biquad_a[12] = self.biquad_a[11];
                self.biquad_a[11] = input_sample_r;
                self.biquad_a[14] = self.biquad_a[13];
                if out_sample > clip_threshold {
                    out_sample = clip_threshold;
                }
                if out_sample < -clip_threshold {
                    out_sample = -clip_threshold;
                }
                input_sample_r = {
                    self.biquad_a[13] = out_sample;
                    self.biquad_a[13]
                };
                nuke_level_r = {
                    input_sample_r = input_sample_r * a_wet + nuke_level_r * (1.0 - a_wet);
                    input_sample_r
                };
            }
            if b_wet > 0.0 {
                out_sample = self.biquad_b[2] * input_sample_l
                    + self.biquad_b[3] * self.biquad_b[7]
                    + self.biquad_b[4] * self.biquad_b[8]
                    - self.biquad_b[5] * self.biquad_b[9]
                    - self.biquad_b[6] * self.biquad_b[10];
                self.biquad_b[8] = self.biquad_b[7];
                self.biquad_b[7] = input_sample_l;
                self.biquad_b[10] = self.biquad_b[9];
                if out_sample > clip_threshold {
                    out_sample = clip_threshold;
                }
                if out_sample < -clip_threshold {
                    out_sample = -clip_threshold;
                }
                input_sample_l = {
                    self.biquad_b[9] = out_sample;
                    self.biquad_b[9]
                };
                nuke_level_l = {
                    input_sample_l = input_sample_l * b_wet + nuke_level_l * (1.0 - b_wet);
                    input_sample_l
                };
                out_sample = self.biquad_b[2] * input_sample_r
                    + self.biquad_b[3] * self.biquad_b[11]
                    + self.biquad_b[4] * self.biquad_b[12]
                    - self.biquad_b[5] * self.biquad_b[13]
                    - self.biquad_b[6] * self.biquad_b[14];
                self.biquad_b[12] = self.biquad_b[11];
                self.biquad_b[11] = input_sample_r;
                self.biquad_b[14] = self.biquad_b[13];
                if out_sample > clip_threshold {
                    out_sample = clip_threshold;
                }
                if out_sample < -clip_threshold {
                    out_sample = -clip_threshold;
                }
                input_sample_r = {
                    self.biquad_b[13] = out_sample;
                    self.biquad_b[13]
                };
                nuke_level_r = {
                    input_sample_r = input_sample_r * b_wet + nuke_level_r * (1.0 - b_wet);
                    input_sample_r
                };
            }
            if c_wet > 0.0 {
                out_sample = self.biquad_c[2] * input_sample_l
                    + self.biquad_c[3] * self.biquad_c[7]
                    + self.biquad_c[4] * self.biquad_c[8]
                    - self.biquad_c[5] * self.biquad_c[9]
                    - self.biquad_c[6] * self.biquad_c[10];
                self.biquad_c[8] = self.biquad_c[7];
                self.biquad_c[7] = input_sample_l;
                self.biquad_c[10] = self.biquad_c[9];
                if out_sample > clip_threshold {
                    out_sample = clip_threshold;
                }
                if out_sample < -clip_threshold {
                    out_sample = -clip_threshold;
                }
                input_sample_l = {
                    self.biquad_c[9] = out_sample;
                    self.biquad_c[9]
                };
                nuke_level_l = {
                    input_sample_l = input_sample_l * c_wet + nuke_level_l * (1.0 - c_wet);
                    input_sample_l
                };
                out_sample = self.biquad_c[2] * input_sample_r
                    + self.biquad_c[3] * self.biquad_c[11]
                    + self.biquad_c[4] * self.biquad_c[12]
                    - self.biquad_c[5] * self.biquad_c[13]
                    - self.biquad_c[6] * self.biquad_c[14];
                self.biquad_c[12] = self.biquad_c[11];
                self.biquad_c[11] = input_sample_r;
                self.biquad_c[14] = self.biquad_c[13];
                if out_sample > clip_threshold {
                    out_sample = clip_threshold;
                }
                if out_sample < -clip_threshold {
                    out_sample = -clip_threshold;
                }
                input_sample_r = {
                    self.biquad_c[13] = out_sample;
                    self.biquad_c[13]
                };
                nuke_level_r = {
                    input_sample_r = input_sample_r * c_wet + nuke_level_r * (1.0 - c_wet);
                    input_sample_r
                };
            }
            if d_wet > 0.0 {
                out_sample = self.biquad_d[2] * input_sample_l
                    + self.biquad_d[3] * self.biquad_d[7]
                    + self.biquad_d[4] * self.biquad_d[8]
                    - self.biquad_d[5] * self.biquad_d[9]
                    - self.biquad_d[6] * self.biquad_d[10];
                self.biquad_d[8] = self.biquad_d[7];
                self.biquad_d[7] = input_sample_l;
                self.biquad_d[10] = self.biquad_d[9];
                if out_sample > clip_threshold {
                    out_sample = clip_threshold;
                }
                if out_sample < -clip_threshold {
                    out_sample = -clip_threshold;
                }
                input_sample_l = {
                    self.biquad_d[9] = out_sample;
                    self.biquad_d[9]
                };
                input_sample_l = input_sample_l * d_wet + nuke_level_l * (1.0 - d_wet);

                out_sample = self.biquad_d[2] * input_sample_r
                    + self.biquad_d[3] * self.biquad_d[11]
                    + self.biquad_d[4] * self.biquad_d[12]
                    - self.biquad_d[5] * self.biquad_d[13]
                    - self.biquad_d[6] * self.biquad_d[14];
                self.biquad_d[12] = self.biquad_d[11];
                self.biquad_d[11] = input_sample_r;
                self.biquad_d[14] = self.biquad_d[13];
                if out_sample > clip_threshold {
                    out_sample = clip_threshold;
                }
                if out_sample < -clip_threshold {
                    out_sample = -clip_threshold;
                }
                input_sample_r = {
                    self.biquad_d[13] = out_sample;
                    self.biquad_d[13]
                };
                input_sample_r = input_sample_r * d_wet + nuke_level_r * (1.0 - d_wet);
            }
            if wet < 1.0 {
                input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * wet;
                input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
