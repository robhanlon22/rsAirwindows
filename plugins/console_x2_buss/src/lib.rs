//! ConsoleX2Buss · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, console::x2::Equalizer, math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleX2Buss",
    "rscx2b",
    &[
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5).unit("freq"),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);

const BEZ_A: usize = 0;
const BEZ_B: usize = 1;
const BEZ_C: usize = 2;
const BEZ_CTRL: usize = 3;
const BEZ_CYCLE: usize = 4;
#[derive(Debug)]
struct State {
    equalizer: Equalizer,
    bez_comp_f: [f64; 5],
    bez_comp_s: [f64; 5],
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
    avg_pos: i32,
    last_slew_l: f64,
    last_slew_r: f64,
    last_slewple_l: f64,
    last_slewple_r: f64,
    pan_a: f64,
    pan_b: f64,
    in_trim_a: f64,
    in_trim_b: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            equalizer: Equalizer::default(),
            bez_comp_f: [0.0; 5],
            bez_comp_s: [0.0; 5],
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
            avg_pos: 0,
            last_slew_l: 0.0,
            last_slew_r: 0.0,
            last_slewple_l: 0.0,
            last_slewple_r: 0.0,
            pan_a: 0.5,
            pan_b: 0.5,
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            noise: noise::Stereo::default(),
        };
        state.bez_comp_f[BEZ_CYCLE] = 1.0;
        state.bez_comp_s[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<11> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 11],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_high,
            control_h_mid,
            control_l_mid,
            control_bass,
            control_high_f,
            control_h_mid_f,
            control_l_mid_f,
            control_bass_f,
            control_thresh,
            control_pan,
            control_fader,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale * 2.0) as i32;
        spacing = spacing.clamp(2, 32);
        self.equalizer.tune(
            [control_high, control_h_mid, control_l_mid, control_bass].map(f64::from),
            [
                control_high_f,
                control_h_mid_f,
                control_l_mid_f,
                control_bass_f,
            ]
            .map(f64::from),
            sample_rate,
        );
        let bez_c_thresh = f64::powf(1.0 - f64::from(control_thresh), 6.0) * 8.0;
        let mut bez_rez: f64 =
            f64::powf(1.0 - f64::from(control_thresh), 12.360679774997898) / overallscale;
        let mut slo_rez = f64::powf(1.0 - f64::from(control_thresh), 10.0) / overallscale;
        slo_rez = slo_rez.clamp(1e-05, 1.0);
        bez_rez = bez_rez.clamp(1e-05, 1.0);
        self.pan_a = self.pan_b;
        self.pan_b = f64::from(control_pan) * 1.57079633;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if input_sample_l > 1.0 {
                input_sample_l = 1.0;
            } else if input_sample_l > 0.0 {
                input_sample_l = -f64::exp_m1(f64::ln_1p(-input_sample_l) * 0.6180339887498949);
            }
            if input_sample_l < -1.0 {
                input_sample_l = -1.0;
            } else if input_sample_l < 0.0 {
                input_sample_l = f64::exp_m1(f64::ln_1p(input_sample_l) * 0.6180339887498949);
            }
            if input_sample_r > 1.0 {
                input_sample_r = 1.0;
            } else if input_sample_r > 0.0 {
                input_sample_r = -f64::exp_m1(f64::ln_1p(-input_sample_r) * 0.6180339887498949);
            }
            if input_sample_r < -1.0 {
                input_sample_r = -1.0;
            } else if input_sample_r < 0.0 {
                input_sample_r = f64::exp_m1(f64::ln_1p(input_sample_r) * 0.6180339887498949);
            }
            [input_sample_l, input_sample_r] =
                self.equalizer.process([input_sample_l, input_sample_r]);
            if bez_c_thresh > 0.0 {
                input_sample_l *= bez_c_thresh * 0.5 + 1.0;
                input_sample_r *= bez_c_thresh * 0.5 + 1.0;
                self.bez_comp_f[BEZ_CYCLE] += bez_rez;
                self.bez_comp_f[BEZ_CTRL] +=
                    f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)) * bez_rez;
                if self.bez_comp_f[BEZ_CYCLE] > 1.0 {
                    self.bez_comp_f[BEZ_CYCLE] -= 1.0;
                    self.bez_comp_f[BEZ_C] = self.bez_comp_f[BEZ_B];
                    self.bez_comp_f[BEZ_B] = self.bez_comp_f[BEZ_A];
                    self.bez_comp_f[BEZ_A] = self.bez_comp_f[BEZ_CTRL];
                    self.bez_comp_f[BEZ_CTRL] = 0.0;
                }
                self.bez_comp_s[BEZ_CYCLE] += slo_rez;
                self.bez_comp_s[BEZ_CTRL] +=
                    f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)) * slo_rez;
                if self.bez_comp_s[BEZ_CYCLE] > 1.0 {
                    self.bez_comp_s[BEZ_CYCLE] -= 1.0;
                    self.bez_comp_s[BEZ_C] = self.bez_comp_s[BEZ_B];
                    self.bez_comp_s[BEZ_B] = self.bez_comp_s[BEZ_A];
                    self.bez_comp_s[BEZ_A] = self.bez_comp_s[BEZ_CTRL];
                    self.bez_comp_s[BEZ_CTRL] = 0.0;
                }
                let cbf: f64 = self.bez_comp_f[BEZ_C] * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                    + self.bez_comp_f[BEZ_B] * self.bez_comp_f[BEZ_CYCLE];
                let baf: f64 = self.bez_comp_f[BEZ_B] * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                    + self.bez_comp_f[BEZ_A] * self.bez_comp_f[BEZ_CYCLE];
                let cbaf: f64 = (self.bez_comp_f[BEZ_B]
                    + cbf * (1.0 - self.bez_comp_f[BEZ_CYCLE])
                    + baf * self.bez_comp_f[BEZ_CYCLE])
                    * 0.5;
                let cbs: f64 = self.bez_comp_s[BEZ_C] * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                    + self.bez_comp_s[BEZ_B] * self.bez_comp_s[BEZ_CYCLE];
                let bas: f64 = self.bez_comp_s[BEZ_B] * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                    + self.bez_comp_s[BEZ_A] * self.bez_comp_s[BEZ_CYCLE];
                let cbas: f64 = (self.bez_comp_s[BEZ_B]
                    + cbs * (1.0 - self.bez_comp_s[BEZ_CYCLE])
                    + bas * self.bez_comp_s[BEZ_CYCLE])
                    * 0.5;
                let mut cba_max: f64 = f64::max(cbas, cbaf);
                if cba_max > 0.0 {
                    cba_max = 1.0 / cba_max;
                }
                let cba_fade: f64 = (cbas * -cba_max + cbaf * cba_max + 1.0) * 0.5;
                input_sample_l *= 1.0
                    - f64::min(
                        (cbas * (1.0 - cba_fade) + cbaf * cba_fade) * bez_c_thresh,
                        1.0,
                    );
                input_sample_r *= 1.0
                    - f64::min(
                        (cbas * (1.0 - cba_fade) + cbaf * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            } else {
                self.bez_comp_f[BEZ_CTRL] = 0.0;
                self.bez_comp_s[BEZ_CTRL] = 0.0;
            }
            let mut gain_r: f64 = ramp.between(self.pan_a, self.pan_b);
            let mut gain_l: f64 = 1.57079633 - gain_r;
            gain_r = f64::sin(gain_r);
            gain_l = f64::sin(gain_l);
            let mut gain: f64 = ramp.between(self.in_trim_a, self.in_trim_b);
            if gain > 1.0 {
                gain *= gain;
            }
            if gain < 1.0 {
                gain = 1.0 - f64::powf(1.0 - gain, 2.0);
            }
            gain *= 2.0;
            input_sample_l = input_sample_l * gain_l * gain;
            input_sample_r = input_sample_r * gain_r * gain;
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
            self.avg_pos += 1;
            self.last_slew_l += f64::abs(self.last_slewple_l - input_sample_l);
            self.last_slewple_l = input_sample_l;
            let avg_slew_l: f64 = f64::min(
                self.last_slew_l * self.last_slew_l * (0.0635 - overallscale * 0.0018436),
                1.0,
            );
            self.last_slew_l = f64::max(self.last_slew_l * 0.78, 2.3999632297286535);
            self.last_slew_r += f64::abs(self.last_slewple_r - input_sample_r);
            self.last_slewple_r = input_sample_r;
            let avg_slew_r: f64 = f64::min(
                self.last_slew_r * self.last_slew_r * (0.0635 - overallscale * 0.0018436),
                1.0,
            );
            self.last_slew_r = f64::max(self.last_slew_r * 0.78, 2.3999632297286535);
            input_sample_l = input_sample_l * (1.0 - avg_slew_l) + dark_sample_l * avg_slew_l;
            input_sample_r = input_sample_r * (1.0 - avg_slew_r) + dark_sample_r * avg_slew_r;
            input_sample_l = input_sample_l.clamp(-2.032610446872596, 2.032610446872596);
            let mut x_: f64 = input_sample_l * input_sample_l;
            let mut sat: f64 = input_sample_l * x_;
            input_sample_l -= sat * 0.125;
            sat *= x_;
            input_sample_l += sat * 0.0078125;
            sat *= x_;
            input_sample_l -= sat * 0.000244140625;
            sat *= x_;
            input_sample_l += sat * 3.814697265625e-06;
            sat *= x_;
            input_sample_l -= sat * 2.9802322387695312e-08;

            input_sample_r = input_sample_r.clamp(-2.032610446872596, 2.032610446872596);
            x_ = input_sample_r * input_sample_r;
            sat = input_sample_r * x_;
            input_sample_r -= sat * 0.125;
            sat *= x_;
            input_sample_r += sat * 0.0078125;
            sat *= x_;
            input_sample_r -= sat * 0.000244140625;
            sat *= x_;
            input_sample_r += sat * 3.814697265625e-06;
            sat *= x_;
            input_sample_r -= sat * 2.9802322387695312e-08;

            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
