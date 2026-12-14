//! EQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "EQ",
    "rseqeq",
    &[
        Parameter::new("Treble", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Lowpass", 1.0)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("TrebFrq", 0.4)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("BassFrq", 0.4)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("Hipass", 0.0)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("OutGain", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    last2_sample_l: f64,
    last_sample_r: f64,
    last2_sample_r: f64,
    iir_high_sample_la: f64,
    iir_high_sample_lb: f64,
    iir_high_sample_lc: f64,
    iir_high_sample_ld: f64,
    iir_high_sample_le: f64,
    iir_low_sample_la: f64,
    iir_low_sample_lb: f64,
    iir_low_sample_lc: f64,
    iir_low_sample_ld: f64,
    iir_low_sample_le: f64,
    iir_high_sample_l: f64,
    iir_low_sample_l: f64,
    iir_high_sample_ra: f64,
    iir_high_sample_rb: f64,
    iir_high_sample_rc: f64,
    iir_high_sample_rd: f64,
    iir_high_sample_re: f64,
    iir_low_sample_ra: f64,
    iir_low_sample_rb: f64,
    iir_low_sample_rc: f64,
    iir_low_sample_rd: f64,
    iir_low_sample_re: f64,
    iir_high_sample_r: f64,
    iir_low_sample_r: f64,
    triplet_la: f64,
    triplet_lb: f64,
    triplet_lc: f64,
    triplet_factor_l: f64,
    triplet_ra: f64,
    triplet_rb: f64,
    triplet_rc: f64,
    triplet_factor_r: f64,
    lowpass_sample_laa: f64,
    lowpass_sample_lab: f64,
    lowpass_sample_lba: f64,
    lowpass_sample_lbb: f64,
    lowpass_sample_lca: f64,
    lowpass_sample_lcb: f64,
    lowpass_sample_lda: f64,
    lowpass_sample_ldb: f64,
    lowpass_sample_le: f64,
    lowpass_sample_lf: f64,
    lowpass_sample_lg: f64,
    lowpass_sample_raa: f64,
    lowpass_sample_rab: f64,
    lowpass_sample_rba: f64,
    lowpass_sample_rbb: f64,
    lowpass_sample_rca: f64,
    lowpass_sample_rcb: f64,
    lowpass_sample_rda: f64,
    lowpass_sample_rdb: f64,
    lowpass_sample_re: f64,
    lowpass_sample_rf: f64,
    lowpass_sample_rg: f64,
    highpass_sample_laa: f64,
    highpass_sample_lab: f64,
    highpass_sample_lba: f64,
    highpass_sample_lbb: f64,
    highpass_sample_lca: f64,
    highpass_sample_lcb: f64,
    highpass_sample_lda: f64,
    highpass_sample_ldb: f64,
    highpass_sample_le: f64,
    highpass_sample_lf: f64,
    highpass_sample_raa: f64,
    highpass_sample_rab: f64,
    highpass_sample_rba: f64,
    highpass_sample_rbb: f64,
    highpass_sample_rca: f64,
    highpass_sample_rcb: f64,
    highpass_sample_rda: f64,
    highpass_sample_rdb: f64,
    highpass_sample_re: f64,
    highpass_sample_rf: f64,
    flip: bool,
    flipthree: i32,
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_treble, control_mid, control_bass, control_lowpass, control_treb_frq, control_bass_frq, control_hipass, control_out_gain] =
            params;
        let overallscale = sample_rate;

        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut high_sample_l: f64 = 0.0;
        let mut mid_sample_l: f64;
        let mut bass_sample_l: f64 = 0.0;
        let mut high_sample_r: f64 = 0.0;
        let mut mid_sample_r: f64;
        let mut bass_sample_r: f64 = 0.0;
        let mut density_a = f64::from(control_treble) * 12.0 - 6.0;
        let mut density_b = f64::from(control_mid) * 12.0 - 6.0;
        let mut density_c = f64::from(control_bass) * 12.0 - 6.0;
        let mut engage_eq: bool = true;
        if 0.0 == density_a && 0.0 == density_b && 0.0 == density_c {
            engage_eq = false;
        }
        density_a = f64::powf(10.0, density_a / 20.0) - 1.0;
        density_b = f64::powf(10.0, density_b / 20.0) - 1.0;
        density_c = f64::powf(10.0, density_c / 20.0) - 1.0;
        let triplet_intensity: f64 = -density_a;
        let mut iir_amount_c: f64 =
            (f64::from(control_lowpass * control_lowpass) * 15.0 + 1.0) * 0.0188 + 0.7;
        if iir_amount_c > 1.0 {
            iir_amount_c = 1.0;
        }
        let mut engage_lowpass: bool = false;
        if f64::from(control_lowpass * control_lowpass) * 15.0 + 1.0 < 15.99 {
            engage_lowpass = true;
        }
        let iir_amount_a: f64 =
            (f64::from(control_treb_frq * control_treb_frq) * 15.0 + 1.0) * 1000.0 / overallscale;
        let iir_amount_b: f64 =
            (f64::from(control_bass_frq * control_bass_frq) * 1570.0 + 30.0) * 10.0 / overallscale;
        let iir_amount_d: f64 =
            (f64::from(control_hipass * control_hipass) * 1570.0 + 30.0) * 1.0 / overallscale;
        let mut engage_highpass: bool = false;
        if f64::from(control_hipass * control_hipass) * 1570.0 + 30.0 > 30.01 {
            engage_highpass = true;
        }
        let mut bridgerectifier: f64;
        let out_a = f64::abs(density_a);
        let out_b = f64::abs(density_b);
        let out_c = f64::abs(density_c);
        let outputgain = f64::powf(10.0, (f64::from(control_out_gain) * 36.0 - 18.0) / 20.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.last2_sample_l = self.last_sample_l;
            self.last_sample_l = input_sample_l;
            self.last2_sample_r = self.last_sample_r;
            self.last_sample_r = input_sample_r;
            self.flip = !self.flip;
            self.flipthree += 1;
            if self.flipthree < 1 || self.flipthree > 3 {
                self.flipthree = 1;
            }
            if engage_highpass {
                if self.flip {
                    self.highpass_sample_laa = self.highpass_sample_laa * (1.0 - iir_amount_d)
                        + input_sample_l * iir_amount_d;
                    input_sample_l -= self.highpass_sample_laa;
                    self.highpass_sample_lba = self.highpass_sample_lba * (1.0 - iir_amount_d)
                        + input_sample_l * iir_amount_d;
                    input_sample_l -= self.highpass_sample_lba;
                    self.highpass_sample_lca = self.highpass_sample_lca * (1.0 - iir_amount_d)
                        + input_sample_l * iir_amount_d;
                    input_sample_l -= self.highpass_sample_lca;
                    self.highpass_sample_lda = self.highpass_sample_lda * (1.0 - iir_amount_d)
                        + input_sample_l * iir_amount_d;
                    input_sample_l -= self.highpass_sample_lda;
                } else {
                    self.highpass_sample_lab = self.highpass_sample_lab * (1.0 - iir_amount_d)
                        + input_sample_l * iir_amount_d;
                    input_sample_l -= self.highpass_sample_lab;
                    self.highpass_sample_lbb = self.highpass_sample_lbb * (1.0 - iir_amount_d)
                        + input_sample_l * iir_amount_d;
                    input_sample_l -= self.highpass_sample_lbb;
                    self.highpass_sample_lcb = self.highpass_sample_lcb * (1.0 - iir_amount_d)
                        + input_sample_l * iir_amount_d;
                    input_sample_l -= self.highpass_sample_lcb;
                    self.highpass_sample_ldb = self.highpass_sample_ldb * (1.0 - iir_amount_d)
                        + input_sample_l * iir_amount_d;
                    input_sample_l -= self.highpass_sample_ldb;
                }
                self.highpass_sample_le =
                    self.highpass_sample_le * (1.0 - iir_amount_d) + input_sample_l * iir_amount_d;
                input_sample_l -= self.highpass_sample_le;
                self.highpass_sample_lf =
                    self.highpass_sample_lf * (1.0 - iir_amount_d) + input_sample_l * iir_amount_d;
                input_sample_l -= self.highpass_sample_lf;
                if self.flip {
                    self.highpass_sample_raa = self.highpass_sample_raa * (1.0 - iir_amount_d)
                        + input_sample_r * iir_amount_d;
                    input_sample_r -= self.highpass_sample_raa;
                    self.highpass_sample_rba = self.highpass_sample_rba * (1.0 - iir_amount_d)
                        + input_sample_r * iir_amount_d;
                    input_sample_r -= self.highpass_sample_rba;
                    self.highpass_sample_rca = self.highpass_sample_rca * (1.0 - iir_amount_d)
                        + input_sample_r * iir_amount_d;
                    input_sample_r -= self.highpass_sample_rca;
                    self.highpass_sample_rda = self.highpass_sample_rda * (1.0 - iir_amount_d)
                        + input_sample_r * iir_amount_d;
                    input_sample_r -= self.highpass_sample_rda;
                } else {
                    self.highpass_sample_rab = self.highpass_sample_rab * (1.0 - iir_amount_d)
                        + input_sample_r * iir_amount_d;
                    input_sample_r -= self.highpass_sample_rab;
                    self.highpass_sample_rbb = self.highpass_sample_rbb * (1.0 - iir_amount_d)
                        + input_sample_r * iir_amount_d;
                    input_sample_r -= self.highpass_sample_rbb;
                    self.highpass_sample_rcb = self.highpass_sample_rcb * (1.0 - iir_amount_d)
                        + input_sample_r * iir_amount_d;
                    input_sample_r -= self.highpass_sample_rcb;
                    self.highpass_sample_rdb = self.highpass_sample_rdb * (1.0 - iir_amount_d)
                        + input_sample_r * iir_amount_d;
                    input_sample_r -= self.highpass_sample_rdb;
                }
                self.highpass_sample_re =
                    self.highpass_sample_re * (1.0 - iir_amount_d) + input_sample_r * iir_amount_d;
                input_sample_r -= self.highpass_sample_re;
                self.highpass_sample_rf =
                    self.highpass_sample_rf * (1.0 - iir_amount_d) + input_sample_r * iir_amount_d;
                input_sample_r -= self.highpass_sample_rf;
            }
            if engage_eq {
                match self.flipthree {
                    1 => {
                        self.triplet_factor_l = self.last2_sample_l - input_sample_l;
                        self.triplet_la += self.triplet_factor_l;
                        self.triplet_lc -= self.triplet_factor_l;
                        self.triplet_factor_l = self.triplet_la * triplet_intensity;
                        self.iir_high_sample_lc = self.iir_high_sample_lc * (1.0 - iir_amount_a)
                            + input_sample_l * iir_amount_a;
                        high_sample_l = input_sample_l - self.iir_high_sample_lc;
                        self.iir_low_sample_lc = self.iir_low_sample_lc * (1.0 - iir_amount_b)
                            + input_sample_l * iir_amount_b;
                        bass_sample_l = self.iir_low_sample_lc;
                        self.triplet_factor_r = self.last2_sample_r - input_sample_r;
                        self.triplet_ra += self.triplet_factor_r;
                        self.triplet_rc -= self.triplet_factor_r;
                        self.triplet_factor_r = self.triplet_ra * triplet_intensity;
                        self.iir_high_sample_rc = self.iir_high_sample_rc * (1.0 - iir_amount_a)
                            + input_sample_r * iir_amount_a;
                        high_sample_r = input_sample_r - self.iir_high_sample_rc;
                        self.iir_low_sample_rc = self.iir_low_sample_rc * (1.0 - iir_amount_b)
                            + input_sample_r * iir_amount_b;
                        bass_sample_r = self.iir_low_sample_rc;
                    }
                    2 => {
                        self.triplet_factor_l = self.last2_sample_l - input_sample_l;
                        self.triplet_lb += self.triplet_factor_l;
                        self.triplet_la -= self.triplet_factor_l;
                        self.triplet_factor_l = self.triplet_lb * triplet_intensity;
                        self.iir_high_sample_ld = self.iir_high_sample_ld * (1.0 - iir_amount_a)
                            + input_sample_l * iir_amount_a;
                        high_sample_l = input_sample_l - self.iir_high_sample_ld;
                        self.iir_low_sample_ld = self.iir_low_sample_ld * (1.0 - iir_amount_b)
                            + input_sample_l * iir_amount_b;
                        bass_sample_l = self.iir_low_sample_ld;
                        self.triplet_factor_r = self.last2_sample_r - input_sample_r;
                        self.triplet_rb += self.triplet_factor_r;
                        self.triplet_ra -= self.triplet_factor_r;
                        self.triplet_factor_r = self.triplet_rb * triplet_intensity;
                        self.iir_high_sample_rd = self.iir_high_sample_rd * (1.0 - iir_amount_a)
                            + input_sample_r * iir_amount_a;
                        high_sample_r = input_sample_r - self.iir_high_sample_rd;
                        self.iir_low_sample_rd = self.iir_low_sample_rd * (1.0 - iir_amount_b)
                            + input_sample_r * iir_amount_b;
                        bass_sample_r = self.iir_low_sample_rd;
                    }
                    3 => {
                        self.triplet_factor_l = self.last2_sample_l - input_sample_l;
                        self.triplet_lc += self.triplet_factor_l;
                        self.triplet_lb -= self.triplet_factor_l;
                        self.triplet_factor_l = self.triplet_lc * triplet_intensity;
                        self.iir_high_sample_le = self.iir_high_sample_le * (1.0 - iir_amount_a)
                            + input_sample_l * iir_amount_a;
                        high_sample_l = input_sample_l - self.iir_high_sample_le;
                        self.iir_low_sample_le = self.iir_low_sample_le * (1.0 - iir_amount_b)
                            + input_sample_l * iir_amount_b;
                        bass_sample_l = self.iir_low_sample_le;
                        self.triplet_factor_r = self.last2_sample_r - input_sample_r;
                        self.triplet_rc += self.triplet_factor_r;
                        self.triplet_rb -= self.triplet_factor_r;
                        self.triplet_factor_r = self.triplet_rc * triplet_intensity;
                        self.iir_high_sample_re = self.iir_high_sample_re * (1.0 - iir_amount_a)
                            + input_sample_r * iir_amount_a;
                        high_sample_r = input_sample_r - self.iir_high_sample_re;
                        self.iir_low_sample_re = self.iir_low_sample_re * (1.0 - iir_amount_b)
                            + input_sample_r * iir_amount_b;
                        bass_sample_r = self.iir_low_sample_re;
                    }
                    _ => {}
                }
                self.triplet_la /= 2.0;
                self.triplet_lb /= 2.0;
                self.triplet_lc /= 2.0;
                high_sample_l += self.triplet_factor_l;
                self.triplet_ra /= 2.0;
                self.triplet_rb /= 2.0;
                self.triplet_rc /= 2.0;
                high_sample_r += self.triplet_factor_r;
                if self.flip {
                    self.iir_high_sample_la = self.iir_high_sample_la * (1.0 - iir_amount_a)
                        + high_sample_l * iir_amount_a;
                    high_sample_l -= self.iir_high_sample_la;
                    self.iir_low_sample_la = self.iir_low_sample_la * (1.0 - iir_amount_b)
                        + bass_sample_l * iir_amount_b;
                    bass_sample_l = self.iir_low_sample_la;
                    self.iir_high_sample_ra = self.iir_high_sample_ra * (1.0 - iir_amount_a)
                        + high_sample_r * iir_amount_a;
                    high_sample_r -= self.iir_high_sample_ra;
                    self.iir_low_sample_ra = self.iir_low_sample_ra * (1.0 - iir_amount_b)
                        + bass_sample_r * iir_amount_b;
                    bass_sample_r = self.iir_low_sample_ra;
                } else {
                    self.iir_high_sample_lb = self.iir_high_sample_lb * (1.0 - iir_amount_a)
                        + high_sample_l * iir_amount_a;
                    high_sample_l -= self.iir_high_sample_lb;
                    self.iir_low_sample_lb = self.iir_low_sample_lb * (1.0 - iir_amount_b)
                        + bass_sample_l * iir_amount_b;
                    bass_sample_l = self.iir_low_sample_lb;
                    self.iir_high_sample_rb = self.iir_high_sample_rb * (1.0 - iir_amount_a)
                        + high_sample_r * iir_amount_a;
                    high_sample_r -= self.iir_high_sample_rb;
                    self.iir_low_sample_rb = self.iir_low_sample_rb * (1.0 - iir_amount_b)
                        + bass_sample_r * iir_amount_b;
                    bass_sample_r = self.iir_low_sample_rb;
                }
                self.iir_high_sample_l =
                    self.iir_high_sample_l * (1.0 - iir_amount_a) + high_sample_l * iir_amount_a;
                high_sample_l -= self.iir_high_sample_l;
                self.iir_low_sample_l =
                    self.iir_low_sample_l * (1.0 - iir_amount_b) + bass_sample_l * iir_amount_b;
                bass_sample_l = self.iir_low_sample_l;
                self.iir_high_sample_r =
                    self.iir_high_sample_r * (1.0 - iir_amount_a) + high_sample_r * iir_amount_a;
                high_sample_r -= self.iir_high_sample_r;
                self.iir_low_sample_r =
                    self.iir_low_sample_r * (1.0 - iir_amount_b) + bass_sample_r * iir_amount_b;
                bass_sample_r = self.iir_low_sample_r;
                mid_sample_l = input_sample_l - bass_sample_l - high_sample_l;
                mid_sample_r = input_sample_r - bass_sample_r - high_sample_r;
                high_sample_l *= density_a + 1.0;
                bridgerectifier = f64::abs(high_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_a > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if high_sample_l > 0.0 {
                    high_sample_l = high_sample_l * (1.0 - out_a) + bridgerectifier * out_a;
                } else {
                    high_sample_l = high_sample_l * (1.0 - out_a) - bridgerectifier * out_a;
                }
                high_sample_r *= density_a + 1.0;
                bridgerectifier = f64::abs(high_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_a > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if high_sample_r > 0.0 {
                    high_sample_r = high_sample_r * (1.0 - out_a) + bridgerectifier * out_a;
                } else {
                    high_sample_r = high_sample_r * (1.0 - out_a) - bridgerectifier * out_a;
                }
                mid_sample_l *= density_b + 1.0;
                bridgerectifier = f64::abs(mid_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_b > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if mid_sample_l > 0.0 {
                    mid_sample_l = mid_sample_l * (1.0 - out_b) + bridgerectifier * out_b;
                } else {
                    mid_sample_l = mid_sample_l * (1.0 - out_b) - bridgerectifier * out_b;
                }
                mid_sample_r *= density_b + 1.0;
                bridgerectifier = f64::abs(mid_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_b > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if mid_sample_r > 0.0 {
                    mid_sample_r = mid_sample_r * (1.0 - out_b) + bridgerectifier * out_b;
                } else {
                    mid_sample_r = mid_sample_r * (1.0 - out_b) - bridgerectifier * out_b;
                }
                bass_sample_l *= density_c + 1.0;
                bridgerectifier = f64::abs(bass_sample_l) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_c > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if bass_sample_l > 0.0 {
                    bass_sample_l = bass_sample_l * (1.0 - out_c) + bridgerectifier * out_c;
                } else {
                    bass_sample_l = bass_sample_l * (1.0 - out_c) - bridgerectifier * out_c;
                }
                bass_sample_r *= density_c + 1.0;
                bridgerectifier = f64::abs(bass_sample_r) * 1.57079633;
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                if density_c > 0.0 {
                    bridgerectifier = f64::sin(bridgerectifier);
                } else {
                    bridgerectifier = 1.0 - f64::cos(bridgerectifier);
                }
                if bass_sample_r > 0.0 {
                    bass_sample_r = bass_sample_r * (1.0 - out_c) + bridgerectifier * out_c;
                } else {
                    bass_sample_r = bass_sample_r * (1.0 - out_c) - bridgerectifier * out_c;
                }
                input_sample_l = mid_sample_l;
                input_sample_l += high_sample_l;
                input_sample_l += bass_sample_l;
                input_sample_r = mid_sample_r;
                input_sample_r += high_sample_r;
                input_sample_r += bass_sample_r;
            }
            if engage_lowpass {
                if self.flip {
                    self.lowpass_sample_laa = self.lowpass_sample_laa * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_laa;
                    self.lowpass_sample_lba = self.lowpass_sample_lba * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_lba;
                    self.lowpass_sample_lca = self.lowpass_sample_lca * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_lca;
                    self.lowpass_sample_lda = self.lowpass_sample_lda * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_lda;
                    self.lowpass_sample_le = self.lowpass_sample_le * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_le;
                    self.lowpass_sample_raa = self.lowpass_sample_raa * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_raa;
                    self.lowpass_sample_rba = self.lowpass_sample_rba * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_rba;
                    self.lowpass_sample_rca = self.lowpass_sample_rca * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_rca;
                    self.lowpass_sample_rda = self.lowpass_sample_rda * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_rda;
                    self.lowpass_sample_re = self.lowpass_sample_re * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_re;
                } else {
                    self.lowpass_sample_lab = self.lowpass_sample_lab * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_lab;
                    self.lowpass_sample_lbb = self.lowpass_sample_lbb * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_lbb;
                    self.lowpass_sample_lcb = self.lowpass_sample_lcb * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_lcb;
                    self.lowpass_sample_ldb = self.lowpass_sample_ldb * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_ldb;
                    self.lowpass_sample_lf = self.lowpass_sample_lf * (1.0 - iir_amount_c)
                        + input_sample_l * iir_amount_c;
                    input_sample_l = self.lowpass_sample_lf;
                    self.lowpass_sample_rab = self.lowpass_sample_rab * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_rab;
                    self.lowpass_sample_rbb = self.lowpass_sample_rbb * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_rbb;
                    self.lowpass_sample_rcb = self.lowpass_sample_rcb * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_rcb;
                    self.lowpass_sample_rdb = self.lowpass_sample_rdb * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_rdb;
                    self.lowpass_sample_rf = self.lowpass_sample_rf * (1.0 - iir_amount_c)
                        + input_sample_r * iir_amount_c;
                    input_sample_r = self.lowpass_sample_rf;
                }
                self.lowpass_sample_lg =
                    self.lowpass_sample_lg * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                self.lowpass_sample_rg =
                    self.lowpass_sample_rg * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_l =
                    self.lowpass_sample_lg * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_r =
                    self.lowpass_sample_rg * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
            }
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
