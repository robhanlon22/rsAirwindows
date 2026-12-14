//! Channel9 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Neve", "API", "SSL", "Teac", "Mackie"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Channel9",
    "rscha9",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0)
            .curve(|x| (x * 200.0).trunc())
            .unit("%"),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    iir_sample_la: f64,
    iir_sample_ra: f64,
    iir_sample_lb: f64,
    iir_sample_rb: f64,
    last_sample_al: f64,
    last_sample_bl: f64,
    last_sample_cl: f64,
    last_sample_ar: f64,
    last_sample_br: f64,
    last_sample_cr: f64,
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    iir_amount: f64,
    threshold: f64,
    cutoff: f64,
    flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            iir_sample_la: 0.0,
            iir_sample_ra: 0.0,
            iir_sample_lb: 0.0,
            iir_sample_rb: 0.0,
            last_sample_al: 0.0,
            last_sample_bl: 0.0,
            last_sample_cl: 0.0,
            last_sample_ar: 0.0,
            last_sample_br: 0.0,
            last_sample_cr: 0.0,
            biquad_a: [0.0; 15],
            biquad_b: [0.0; 15],
            iir_amount: 0.005832,
            threshold: 0.33362176,
            cutoff: 28811.0,
            flip: false,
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
        let &[control_console_type, control_drive, control_output] = params;
        match MODES.index(control_console_type) {
            0 => {
                self.iir_amount = 0.005832;
                self.threshold = 0.33362176;
                self.cutoff = 28811.0;
            }
            1 => {
                self.iir_amount = 0.004096;
                self.threshold = 0.59969536;
                self.cutoff = 27216.0;
            }
            2 => {
                self.iir_amount = 0.004913;
                self.threshold = 0.84934656;
                self.cutoff = 23011.0;
            }
            3 => {
                self.iir_amount = 0.009216;
                self.threshold = 0.149;
                self.cutoff = 18544.0;
            }
            4 => {
                self.iir_amount = 0.011449;
                self.threshold = 0.092;
                self.cutoff = 19748.0;
            }
            _ => {}
        }
        let overallscale = crate::math::scale(sample_rate);
        let localiir_amount: f64 = self.iir_amount / overallscale;
        let localthreshold: f64 = self.threshold;
        let mut density = f64::from(control_drive) * 2.0;
        let mut phattity: f64 = density - 1.0;
        if density > 1.0 {
            density = 1.0;
        }
        if phattity < 0.0 {
            phattity = 0.0;
        }
        let non_lin: f64 = 5.0 - density;
        self.biquad_b[0] = {
            self.biquad_a[0] = self.cutoff / sample_rate;
            self.biquad_a[0]
        };
        self.biquad_a[1] = 1.618033988749895;
        self.biquad_b[1] = 0.6180339887498949;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k * k * norm;
        self.biquad_a[3] = 2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k * k * norm;
        self.biquad_b[3] = 2.0 * self.biquad_b[2];
        self.biquad_b[4] = self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut temp_sample: f64;
            if self.biquad_a[0] < 0.49999 {
                temp_sample = self.biquad_a[2] * input_sample_l
                    + self.biquad_a[3] * self.biquad_a[7]
                    + self.biquad_a[4] * self.biquad_a[8]
                    - self.biquad_a[5] * self.biquad_a[9]
                    - self.biquad_a[6] * self.biquad_a[10];
                self.biquad_a[8] = self.biquad_a[7];
                self.biquad_a[7] = input_sample_l;
                if f64::abs(temp_sample) < 1.18e-37 {
                    temp_sample = 0.0;
                }
                input_sample_l = temp_sample;
                self.biquad_a[10] = self.biquad_a[9];
                self.biquad_a[9] = input_sample_l;
                temp_sample = self.biquad_a[2] * input_sample_r
                    + self.biquad_a[3] * self.biquad_a[11]
                    + self.biquad_a[4] * self.biquad_a[12]
                    - self.biquad_a[5] * self.biquad_a[13]
                    - self.biquad_a[6] * self.biquad_a[14];
                self.biquad_a[12] = self.biquad_a[11];
                self.biquad_a[11] = input_sample_r;
                if f64::abs(temp_sample) < 1.18e-37 {
                    temp_sample = 0.0;
                }
                input_sample_r = temp_sample;
                self.biquad_a[14] = self.biquad_a[13];
                self.biquad_a[13] = input_sample_r;
            }
            let dielectric_scale_l = f64::abs(2.0 - (input_sample_l + non_lin) / non_lin);
            let dielectric_scale_r = f64::abs(2.0 - (input_sample_r + non_lin) / non_lin);
            if self.flip {
                if f64::abs(self.iir_sample_la) < 1.18e-37 {
                    self.iir_sample_la = 0.0;
                }
                self.iir_sample_la = self.iir_sample_la
                    * (1.0 - localiir_amount * dielectric_scale_l)
                    + input_sample_l * localiir_amount * dielectric_scale_l;
                input_sample_l -= self.iir_sample_la;
                if f64::abs(self.iir_sample_ra) < 1.18e-37 {
                    self.iir_sample_ra = 0.0;
                }
                self.iir_sample_ra = self.iir_sample_ra
                    * (1.0 - localiir_amount * dielectric_scale_r)
                    + input_sample_r * localiir_amount * dielectric_scale_r;
                input_sample_r -= self.iir_sample_ra;
            } else {
                if f64::abs(self.iir_sample_lb) < 1.18e-37 {
                    self.iir_sample_lb = 0.0;
                }
                self.iir_sample_lb = self.iir_sample_lb
                    * (1.0 - localiir_amount * dielectric_scale_l)
                    + input_sample_l * localiir_amount * dielectric_scale_l;
                input_sample_l -= self.iir_sample_lb;
                if f64::abs(self.iir_sample_rb) < 1.18e-37 {
                    self.iir_sample_rb = 0.0;
                }
                self.iir_sample_rb = self.iir_sample_rb
                    * (1.0 - localiir_amount * dielectric_scale_r)
                    + input_sample_r * localiir_amount * dielectric_scale_r;
                input_sample_r -= self.iir_sample_rb;
            }
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            let phat_sample_l = f64::sin(input_sample_l * 1.57079633);
            input_sample_l *= 1.2533141373155;
            let dist_sample_l: f64 = f64::sin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                });
            input_sample_l = dist_sample_l;
            if density < 1.0 {
                input_sample_l = dry_sample_l * (1.0 - density) + dist_sample_l * density;
            }
            if phattity > 0.0 {
                input_sample_l = input_sample_l * (1.0 - phattity) + phat_sample_l * phattity;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            let phat_sample_r = f64::sin(input_sample_r * 1.57079633);
            input_sample_r *= 1.2533141373155;
            let dist_sample_r: f64 = f64::sin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                });
            input_sample_r = dist_sample_r;
            if density < 1.0 {
                input_sample_r = dry_sample_r * (1.0 - density) + dist_sample_r * density;
            }
            if phattity > 0.0 {
                input_sample_r = input_sample_r * (1.0 - phattity) + phat_sample_r * phattity;
            }
            let mut clamp: f64 = (self.last_sample_bl - self.last_sample_cl) * 0.381966011250105;
            clamp -= (self.last_sample_al - self.last_sample_bl) * 0.6180339887498949;
            clamp += input_sample_l - self.last_sample_al;
            self.last_sample_cl = self.last_sample_bl;
            self.last_sample_bl = self.last_sample_al;
            self.last_sample_al = input_sample_l;
            if clamp > localthreshold {
                input_sample_l = self.last_sample_bl + localthreshold;
            }
            if -clamp > localthreshold {
                input_sample_l = self.last_sample_bl - localthreshold;
            }
            self.last_sample_al =
                self.last_sample_al * 0.381966011250105 + input_sample_l * 0.6180339887498949;
            clamp = (self.last_sample_br - self.last_sample_cr) * 0.381966011250105;
            clamp -= (self.last_sample_ar - self.last_sample_br) * 0.6180339887498949;
            clamp += input_sample_r - self.last_sample_ar;
            self.last_sample_cr = self.last_sample_br;
            self.last_sample_br = self.last_sample_ar;
            self.last_sample_ar = input_sample_r;
            if clamp > localthreshold {
                input_sample_r = self.last_sample_br + localthreshold;
            }
            if -clamp > localthreshold {
                input_sample_r = self.last_sample_br - localthreshold;
            }
            self.last_sample_ar =
                self.last_sample_ar * 0.381966011250105 + input_sample_r * 0.6180339887498949;
            self.flip = !self.flip;
            if f64::from(control_output) < 1.0 {
                input_sample_l *= f64::from(control_output);
                input_sample_r *= f64::from(control_output);
            }
            if self.biquad_b[0] < 0.49999 {
                temp_sample = self.biquad_b[2] * input_sample_l
                    + self.biquad_b[3] * self.biquad_b[7]
                    + self.biquad_b[4] * self.biquad_b[8]
                    - self.biquad_b[5] * self.biquad_b[9]
                    - self.biquad_b[6] * self.biquad_b[10];
                self.biquad_b[8] = self.biquad_b[7];
                self.biquad_b[7] = input_sample_l;
                if f64::abs(temp_sample) < 1.18e-37 {
                    temp_sample = 0.0;
                }
                input_sample_l = temp_sample;
                self.biquad_b[10] = self.biquad_b[9];
                self.biquad_b[9] = input_sample_l;
                temp_sample = self.biquad_b[2] * input_sample_r
                    + self.biquad_b[3] * self.biquad_b[11]
                    + self.biquad_b[4] * self.biquad_b[12]
                    - self.biquad_b[5] * self.biquad_b[13]
                    - self.biquad_b[6] * self.biquad_b[14];
                self.biquad_b[12] = self.biquad_b[11];
                self.biquad_b[11] = input_sample_r;
                if f64::abs(temp_sample) < 1.18e-37 {
                    temp_sample = 0.0;
                }
                input_sample_r = temp_sample;
                self.biquad_b[14] = self.biquad_b[13];
                self.biquad_b[13] = input_sample_r;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
