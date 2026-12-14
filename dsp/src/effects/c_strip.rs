//! CStrip · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "CStrip",
    "rscstr",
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
        Parameter::new("Gate", 0.0),
        Parameter::new("Compres", 0.0),
        Parameter::new("CompSpd", 0.0),
        Parameter::new("TimeLag", 0.0),
        Parameter::new("OutGain", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);

#[derive(Debug)]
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
    was_negative_l: bool,
    zero_cross_l: i32,
    gateroller_l: f64,
    gate_l: f64,
    was_negative_r: bool,
    zero_cross_r: i32,
    gateroller_r: f64,
    gate_r: f64,
    p_l: Box<[f64]>,
    p_r: Box<[f64]>,
    count: i32,
    control_apos_l: f64,
    control_aneg_l: f64,
    control_bpos_l: f64,
    control_bneg_l: f64,
    targetpos_l: f64,
    targetneg_l: f64,
    avg_la: f64,
    avg_lb: f64,
    nvg_la: f64,
    nvg_lb: f64,
    control_apos_r: f64,
    control_aneg_r: f64,
    control_bpos_r: f64,
    control_bneg_r: f64,
    targetpos_r: f64,
    targetneg_r: f64,
    avg_ra: f64,
    avg_rb: f64,
    nvg_ra: f64,
    nvg_rb: f64,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            last_sample_l: 0.0,
            last2_sample_l: 0.0,
            last_sample_r: 0.0,
            last2_sample_r: 0.0,
            iir_high_sample_la: 0.0,
            iir_high_sample_lb: 0.0,
            iir_high_sample_lc: 0.0,
            iir_high_sample_ld: 0.0,
            iir_high_sample_le: 0.0,
            iir_low_sample_la: 0.0,
            iir_low_sample_lb: 0.0,
            iir_low_sample_lc: 0.0,
            iir_low_sample_ld: 0.0,
            iir_low_sample_le: 0.0,
            iir_high_sample_l: 0.0,
            iir_low_sample_l: 0.0,
            iir_high_sample_ra: 0.0,
            iir_high_sample_rb: 0.0,
            iir_high_sample_rc: 0.0,
            iir_high_sample_rd: 0.0,
            iir_high_sample_re: 0.0,
            iir_low_sample_ra: 0.0,
            iir_low_sample_rb: 0.0,
            iir_low_sample_rc: 0.0,
            iir_low_sample_rd: 0.0,
            iir_low_sample_re: 0.0,
            iir_high_sample_r: 0.0,
            iir_low_sample_r: 0.0,
            triplet_la: 0.0,
            triplet_lb: 0.0,
            triplet_lc: 0.0,
            triplet_factor_l: 0.0,
            triplet_ra: 0.0,
            triplet_rb: 0.0,
            triplet_rc: 0.0,
            triplet_factor_r: 0.0,
            lowpass_sample_laa: 0.0,
            lowpass_sample_lab: 0.0,
            lowpass_sample_lba: 0.0,
            lowpass_sample_lbb: 0.0,
            lowpass_sample_lca: 0.0,
            lowpass_sample_lcb: 0.0,
            lowpass_sample_lda: 0.0,
            lowpass_sample_ldb: 0.0,
            lowpass_sample_le: 0.0,
            lowpass_sample_lf: 0.0,
            lowpass_sample_lg: 0.0,
            lowpass_sample_raa: 0.0,
            lowpass_sample_rab: 0.0,
            lowpass_sample_rba: 0.0,
            lowpass_sample_rbb: 0.0,
            lowpass_sample_rca: 0.0,
            lowpass_sample_rcb: 0.0,
            lowpass_sample_rda: 0.0,
            lowpass_sample_rdb: 0.0,
            lowpass_sample_re: 0.0,
            lowpass_sample_rf: 0.0,
            lowpass_sample_rg: 0.0,
            highpass_sample_laa: 0.0,
            highpass_sample_lab: 0.0,
            highpass_sample_lba: 0.0,
            highpass_sample_lbb: 0.0,
            highpass_sample_lca: 0.0,
            highpass_sample_lcb: 0.0,
            highpass_sample_lda: 0.0,
            highpass_sample_ldb: 0.0,
            highpass_sample_le: 0.0,
            highpass_sample_lf: 0.0,
            highpass_sample_raa: 0.0,
            highpass_sample_rab: 0.0,
            highpass_sample_rba: 0.0,
            highpass_sample_rbb: 0.0,
            highpass_sample_rca: 0.0,
            highpass_sample_rcb: 0.0,
            highpass_sample_rda: 0.0,
            highpass_sample_rdb: 0.0,
            highpass_sample_re: 0.0,
            highpass_sample_rf: 0.0,
            flip: false,
            flipthree: 0,
            was_negative_l: false,
            zero_cross_l: 0,
            gateroller_l: 0.0,
            gate_l: 0.0,
            was_negative_r: false,
            zero_cross_r: 0,
            gateroller_r: 0.0,
            gate_r: 0.0,
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0.0, 4099),
            p_r: crate::buffer(old.map(|s| &mut s.p_r), 0.0, 4099),
            count: 0,
            control_apos_l: 1.0,
            control_aneg_l: 1.0,
            control_bpos_l: 1.0,
            control_bneg_l: 1.0,
            targetpos_l: 1.0,
            targetneg_l: 1.0,
            avg_la: 0.0,
            avg_lb: 0.0,
            nvg_la: 0.0,
            nvg_lb: 0.0,
            control_apos_r: 1.0,
            control_aneg_r: 1.0,
            control_bpos_r: 1.0,
            control_bneg_r: 1.0,
            targetpos_r: 1.0,
            targetneg_r: 1.0,
            avg_ra: 0.0,
            avg_rb: 0.0,
            nvg_ra: 0.0,
            nvg_rb: 0.0,
        };
        state.avg_la = state.avg_lb;
        state.nvg_lb = 0.0;
        state.nvg_la = state.nvg_lb;
        state.avg_rb = 0.0;
        state.avg_ra = state.avg_rb;
        state.nvg_rb = 0.0;
        state.nvg_ra = state.nvg_rb;
        state
    }
}

impl Kernel<12> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 12],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_treble, control_mid, control_bass, control_lowpass, control_treb_frq, control_bass_frq, control_hipass, control_gate, control_compres, control_comp_spd, control_time_lag, control_out_gain] =
            params;
        let mut overallscale: f64 = 1.0;
        overallscale /= 44100.0;
        let mut compscale: f64 = overallscale;
        overallscale = sample_rate;
        compscale *= overallscale;
        let fp_old: f64 = 0.6180339887498949;
        let fp_new: f64 = 1.0 - fp_old;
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
        let onthreshold = f64::powf(f64::from(control_gate), 4.0) / 3.0 + 0.00018;
        let offthreshold: f64 = onthreshold * 1.1;
        let mut engage_gate: bool = false;
        if onthreshold > 0.00018 {
            engage_gate = true;
        }
        let release: f64 = 0.028331119964586;
        let absmax: f64 = 220.9;
        let offset = f64::powf(f64::from(control_time_lag), 5.0) * 700.0;
        let near: i32 = f64::floor(f64::abs(offset)) as i32;
        let far_level = f64::abs(offset) - f64::from(near);
        let far: i32 = near + 1;
        let near_level: f64 = 1.0 - far_level;
        let mut engage_timing: bool = false;
        if offset > 0.0 {
            engage_timing = true;
        }
        let mut inputpos: f64;
        let mut inputneg: f64;
        let mut calcpos: f64;
        let mut calcneg: f64;
        let mut outputpos: f64;
        let mut outputneg: f64;
        let mut totalmultiplier: f64;
        let inputgain = f64::powf(f64::from(control_compres), 4.0) * 35.0 + 1.0;
        let mut compoutgain: f64 = inputgain;
        compoutgain -= 1.0;
        compoutgain /= 1.2;
        compoutgain += 1.0;
        let mut divisor: f64 = 0.008 * f64::powf(f64::from(control_comp_spd), 2.0) + 0.0004;
        divisor /= compscale;
        let remainder: f64 = divisor;
        divisor = 1.0 - divisor;
        let mut engage_comp: bool = false;
        if inputgain > 1.0 {
            engage_comp = true;
        }
        let outputgain = f64::powf(10.0, (f64::from(control_out_gain) * 36.0 - 18.0) / 20.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.last2_sample_l = self.last_sample_l;
            self.last_sample_l = input_sample_l;
            self.last2_sample_r = self.last_sample_r;
            self.last_sample_r = input_sample_r;
            if engage_gate {
                if input_sample_l > 0.0 {
                    if self.was_negative_l {
                        self.zero_cross_l = (absmax * 0.3) as i32;
                    }
                    self.was_negative_l = false;
                } else {
                    self.zero_cross_l = i32::wrapping_add(self.zero_cross_l, 1);
                    self.was_negative_l = true;
                }
                if input_sample_r > 0.0 {
                    if self.was_negative_r {
                        self.zero_cross_r = (absmax * 0.3) as i32;
                    }
                    self.was_negative_r = false;
                } else {
                    self.zero_cross_r = i32::wrapping_add(self.zero_cross_r, 1);
                    self.was_negative_r = true;
                }
                if f64::from(self.zero_cross_l) > absmax {
                    self.zero_cross_l = absmax as i32;
                }
                if f64::from(self.zero_cross_r) > absmax {
                    self.zero_cross_r = absmax as i32;
                }
                if self.gate_l == 0.0 {
                    if f64::abs(input_sample_l) > onthreshold {
                        if self.gateroller_l == 0.0 {
                            self.gateroller_l = f64::from(self.zero_cross_l);
                        } else {
                            self.gateroller_l -= release;
                        }
                    } else {
                        self.gateroller_l -= release;
                    }
                } else if f64::abs(input_sample_l) > offthreshold {
                    if self.gateroller_l < f64::from(self.zero_cross_l) {
                        self.gateroller_l = f64::from(self.zero_cross_l);
                    } else {
                        self.gateroller_l -= release;
                    }
                } else {
                    self.gateroller_l -= release;
                }
                if self.gate_r == 0.0 {
                    if f64::abs(input_sample_r) > onthreshold {
                        if self.gateroller_r == 0.0 {
                            self.gateroller_r = f64::from(self.zero_cross_r);
                        } else {
                            self.gateroller_r -= release;
                        }
                    } else {
                        self.gateroller_r -= release;
                    }
                } else if f64::abs(input_sample_r) > offthreshold {
                    if self.gateroller_r < f64::from(self.zero_cross_r) {
                        self.gateroller_r = f64::from(self.zero_cross_r);
                    } else {
                        self.gateroller_r -= release;
                    }
                } else {
                    self.gateroller_r -= release;
                }
                if self.gateroller_l < 0.0 {
                    self.gateroller_l = 0.0;
                }
                if self.gateroller_r < 0.0 {
                    self.gateroller_r = 0.0;
                }
                if self.gateroller_l < 1.0 {
                    self.gate_l = self.gateroller_l;
                    bridgerectifier = 1.0 - f64::cos(f64::abs(input_sample_l));
                    if input_sample_l > 0.0 {
                        input_sample_l =
                            input_sample_l * self.gate_l + bridgerectifier * (1.0 - self.gate_l);
                    } else {
                        input_sample_l =
                            input_sample_l * self.gate_l - bridgerectifier * (1.0 - self.gate_l);
                    }
                    if self.gate_l == 0.0 {
                        input_sample_l = 0.0;
                    }
                } else {
                    self.gate_l = 1.0;
                }
                if self.gateroller_r < 1.0 {
                    self.gate_r = self.gateroller_r;
                    bridgerectifier = 1.0 - f64::cos(f64::abs(input_sample_r));
                    if input_sample_r > 0.0 {
                        input_sample_r =
                            input_sample_r * self.gate_r + bridgerectifier * (1.0 - self.gate_r);
                    } else {
                        input_sample_r =
                            input_sample_r * self.gate_r - bridgerectifier * (1.0 - self.gate_r);
                    }
                    if self.gate_r == 0.0 {
                        input_sample_r = 0.0;
                    }
                } else {
                    self.gate_r = 1.0;
                }
            }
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
            if engage_comp {
                input_sample_l *= inputgain;
                inputpos = input_sample_l * fp_old + self.avg_la * fp_new + 1.0;
                self.avg_la = input_sample_l;
                if inputpos < 0.0 {
                    inputpos = 0.0;
                }
                outputpos = inputpos / 2.0;
                if outputpos > 1.0 {
                    outputpos = 1.0;
                }
                inputpos *= inputpos;
                self.targetpos_l *= divisor;
                self.targetpos_l += inputpos * remainder;
                calcpos = f64::powf(1.0 / self.targetpos_l, 2.0);
                inputneg = -input_sample_l * fp_old + self.nvg_la * fp_new + 1.0;
                self.nvg_la = -input_sample_l;
                if inputneg < 0.0 {
                    inputneg = 0.0;
                }
                outputneg = inputneg / 2.0;
                if outputneg > 1.0 {
                    outputneg = 1.0;
                }
                inputneg *= inputneg;
                self.targetneg_l *= divisor;
                self.targetneg_l += inputneg * remainder;
                calcneg = f64::powf(1.0 / self.targetneg_l, 2.0);
                if input_sample_l > 0.0 {
                    if i32::from(true) == i32::from(self.flip) {
                        self.control_apos_l *= divisor;
                        self.control_apos_l += calcpos * remainder;
                    } else {
                        self.control_bpos_l *= divisor;
                        self.control_bpos_l += calcpos * remainder;
                    }
                } else if i32::from(true) == i32::from(self.flip) {
                    self.control_aneg_l *= divisor;
                    self.control_aneg_l += calcneg * remainder;
                } else {
                    self.control_bneg_l *= divisor;
                    self.control_bneg_l += calcneg * remainder;
                }
                if i32::from(true) == i32::from(self.flip) {
                    totalmultiplier =
                        self.control_apos_l * outputpos + self.control_aneg_l * outputneg;
                } else {
                    totalmultiplier =
                        self.control_bpos_l * outputpos + self.control_bneg_l * outputneg;
                }
                input_sample_l *= totalmultiplier;
                input_sample_l /= compoutgain;
                input_sample_r *= inputgain;
                inputpos = input_sample_r * fp_old + self.avg_ra * fp_new + 1.0;
                self.avg_ra = input_sample_r;
                if inputpos < 0.0 {
                    inputpos = 0.0;
                }
                outputpos = inputpos / 2.0;
                if outputpos > 1.0 {
                    outputpos = 1.0;
                }
                inputpos *= inputpos;
                self.targetpos_r *= divisor;
                self.targetpos_r += inputpos * remainder;
                calcpos = f64::powf(1.0 / self.targetpos_r, 2.0);
                inputneg = -input_sample_r * fp_old + self.nvg_ra * fp_new + 1.0;
                self.nvg_ra = -input_sample_r;
                if inputneg < 0.0 {
                    inputneg = 0.0;
                }
                outputneg = inputneg / 2.0;
                if outputneg > 1.0 {
                    outputneg = 1.0;
                }
                inputneg *= inputneg;
                self.targetneg_r *= divisor;
                self.targetneg_r += inputneg * remainder;
                calcneg = f64::powf(1.0 / self.targetneg_r, 2.0);
                if input_sample_r > 0.0 {
                    if i32::from(true) == i32::from(self.flip) {
                        self.control_apos_r *= divisor;
                        self.control_apos_r += calcpos * remainder;
                    } else {
                        self.control_bpos_r *= divisor;
                        self.control_bpos_r += calcpos * remainder;
                    }
                } else if i32::from(true) == i32::from(self.flip) {
                    self.control_aneg_r *= divisor;
                    self.control_aneg_r += calcneg * remainder;
                } else {
                    self.control_bneg_r *= divisor;
                    self.control_bneg_r += calcneg * remainder;
                }
                if i32::from(true) == i32::from(self.flip) {
                    totalmultiplier =
                        self.control_apos_r * outputpos + self.control_aneg_r * outputneg;
                } else {
                    totalmultiplier =
                        self.control_bpos_r * outputpos + self.control_bneg_r * outputneg;
                }
                input_sample_r *= totalmultiplier;
                input_sample_r /= compoutgain;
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
            if engage_timing {
                if self.count < 1 || self.count > 2048 {
                    self.count = 2048;
                }
                self.p_l[(self.count + 2048) as usize] = {
                    self.p_l[self.count as usize] = input_sample_l;
                    self.p_l[self.count as usize]
                };
                self.p_r[(self.count + 2048) as usize] = {
                    self.p_r[self.count as usize] = input_sample_r;
                    self.p_r[self.count as usize]
                };
                input_sample_l = self.p_l[(self.count + near) as usize] * near_level;
                input_sample_r = self.p_r[(self.count + near) as usize] * near_level;
                input_sample_l += self.p_l[(self.count + far) as usize] * far_level;
                input_sample_r += self.p_r[(self.count + far) as usize] * far_level;
                self.count = i32::wrapping_sub(self.count, 1);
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
