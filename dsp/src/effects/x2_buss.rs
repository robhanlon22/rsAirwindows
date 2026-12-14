//! X2Buss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "X2Buss",
    "rsx2bs",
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
        Parameter::new("Fader", 0.5),
    ],
)
.with_latency(1);

const BIQ_FREQ: usize = 0;
const BIQ_RESO: usize = 1;
const BIQ_A0: usize = 2;
const BIQ_A1: usize = 3;
const BIQ_A2: usize = 4;
const BIQ_B1: usize = 5;
const BIQ_B2: usize = 6;
const BIQ_S_L1: usize = 7;
const BIQ_S_L2: usize = 8;
const BIQ_S_R1: usize = 9;
const BIQ_S_R2: usize = 10;
const BEZ_AL: usize = 0;
const BEZ_BL: usize = 1;
const BEZ_CL: usize = 2;
const BEZ_SAMP_L: usize = 5;
const BEZ_AR: usize = 6;
const BEZ_BR: usize = 7;
const BEZ_CR: usize = 8;
const BEZ_SAMP_R: usize = 11;
const BEZ_CYCLE: usize = 12;
#[derive(Debug)]
struct State {
    high_a: [f64; 11],
    high_b: [f64; 11],
    high_c: [f64; 11],
    high_liir: f64,
    high_riir: f64,
    mid_a: [f64; 11],
    mid_b: [f64; 11],
    mid_c: [f64; 11],
    mid_liir: f64,
    mid_riir: f64,
    low_a: [f64; 11],
    low_b: [f64; 11],
    low_c: [f64; 11],
    low_liir: f64,
    low_riir: f64,
    bez_comp_f: [f64; 13],
    bez_max_f: f64,
    bez_comp_s: [f64; 13],
    last_sample_l: f64,
    intermediate_l: [f64; 18],
    slew_l: [f64; 34],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 18],
    slew_r: [f64; 34],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    in_trim_a: f64,
    in_trim_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            high_a: [0.0; 11],
            high_b: [0.0; 11],
            high_c: [0.0; 11],
            high_liir: 0.0,
            high_riir: 0.0,
            mid_a: [0.0; 11],
            mid_b: [0.0; 11],
            mid_c: [0.0; 11],
            mid_liir: 0.0,
            mid_riir: 0.0,
            low_a: [0.0; 11],
            low_b: [0.0; 11],
            low_c: [0.0; 11],
            low_liir: 0.0,
            low_riir: 0.0,
            bez_comp_f: [0.0; 13],
            bez_max_f: 0.0,
            bez_comp_s: [0.0; 13],
            last_sample_l: 0.0,
            intermediate_l: [0.0; 18],
            slew_l: [0.0; 34],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 18],
            slew_r: [0.0; 34],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            noise: crate::noise::Stereo::default(),
        };
        state.bez_comp_f[BEZ_CYCLE] = 1.0;
        state.bez_comp_s[BEZ_CYCLE] = 1.0;
        state.was_pos_clip_l = false;
        state.was_neg_clip_l = false;
        state.was_pos_clip_r = false;
        state.was_neg_clip_r = false;
        state
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_high = params[0];
        let control_h_mid = params[1];
        let control_l_mid = params[2];
        let control_bass = params[3];
        let control_high_f = params[4];
        let control_h_mid_f = params[5];
        let control_l_mid_f = params[6];
        let control_bass_f = params[7];
        let control_thresh = params[8];
        let control_fader = params[9];
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale * 2.0) as i32;
        spacing = spacing.clamp(2, 32);
        let mut treble_gain = (f64::from(control_high) - 0.5) * 2.0;
        treble_gain = 1.0 + treble_gain * f64::abs(treble_gain) * f64::abs(treble_gain);
        let mut highmid_gain = (f64::from(control_h_mid) - 0.5) * 2.0;
        highmid_gain = 1.0 + highmid_gain * f64::abs(highmid_gain) * f64::abs(highmid_gain);
        let mut lowmid_gain = (f64::from(control_l_mid) - 0.5) * 2.0;
        lowmid_gain = 1.0 + lowmid_gain * f64::abs(lowmid_gain) * f64::abs(lowmid_gain);
        let mut bass_gain = (f64::from(control_bass) - 0.5) * 2.0;
        bass_gain = 1.0 + bass_gain * f64::abs(bass_gain) * f64::abs(bass_gain);
        let treble_ref = f64::from(control_high_f) - 0.5;
        let highmid_ref = f64::from(control_h_mid_f) - 0.5;
        let lowmid_ref = f64::from(control_l_mid_f) - 0.5;
        let bass_ref = f64::from(control_bass_f) - 0.5;
        let high_f: f64 = 0.75 + (treble_ref + treble_ref + treble_ref + highmid_ref) * 0.125;
        let bass_f: f64 = 0.25 + (lowmid_ref + bass_ref + bass_ref + bass_ref) * 0.125;
        let mid_f: f64 = high_f * 0.5 + bass_f * 0.5 + (highmid_ref + lowmid_ref) * 0.125;
        let high_q: f64 = (1.0 + (highmid_ref - treble_ref)).clamp(0.125, 4.0);
        let mid_q: f64 = (1.0 + (lowmid_ref - highmid_ref)).clamp(0.125, 4.0);
        let low_q: f64 = (1.0 + (bass_ref - lowmid_ref)).clamp(0.125, 4.0);
        self.high_a[BIQ_FREQ] = f64::powf(high_f, 3.0) * 20000.0 / sample_rate;
        self.high_c[BIQ_FREQ] = {
            self.high_b[BIQ_FREQ] = {
                self.high_a[BIQ_FREQ] = self.high_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.high_a[BIQ_FREQ]
            };
            self.high_b[BIQ_FREQ]
        };
        let high_freq = f64::powf(high_f, 3.0) * 20000.0;
        let mut omega: f64 = 2.0 * std::f64::consts::PI * (high_freq / sample_rate);
        let mut biq_k: f64 = 2.0 - f64::cos(omega);
        let high_coef: f64 = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
        self.high_a[BIQ_RESO] = 2.2469796 * high_q;
        self.high_b[BIQ_RESO] = 0.80193774 * high_q;
        self.high_c[BIQ_RESO] = 0.55495813 * high_q;
        self.mid_a[BIQ_FREQ] = f64::powf(mid_f, 3.0) * 20000.0 / sample_rate;
        self.mid_c[BIQ_FREQ] = {
            self.mid_b[BIQ_FREQ] = {
                self.mid_a[BIQ_FREQ] = self.mid_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.mid_a[BIQ_FREQ]
            };
            self.mid_b[BIQ_FREQ]
        };
        let mid_freq = f64::powf(mid_f, 3.0) * 20000.0;
        omega = 2.0 * std::f64::consts::PI * (mid_freq / sample_rate);
        biq_k = 2.0 - f64::cos(omega);
        let mid_coef: f64 = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
        self.mid_a[BIQ_RESO] = 2.2469796 * mid_q;
        self.mid_b[BIQ_RESO] = 0.80193774 * mid_q;
        self.mid_c[BIQ_RESO] = 0.55495813 * mid_q;
        self.low_a[BIQ_FREQ] = f64::powf(bass_f, 3.0) * 20000.0 / sample_rate;
        self.low_c[BIQ_FREQ] = {
            self.low_b[BIQ_FREQ] = {
                self.low_a[BIQ_FREQ] = self.low_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.low_a[BIQ_FREQ]
            };
            self.low_b[BIQ_FREQ]
        };
        let low_freq = f64::powf(bass_f, 3.0) * 20000.0;
        omega = 2.0 * std::f64::consts::PI * (low_freq / sample_rate);
        biq_k = 2.0 - f64::cos(omega);
        let low_coef: f64 = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
        self.low_a[BIQ_RESO] = 2.2469796 * low_q;
        self.low_b[BIQ_RESO] = 0.80193774 * low_q;
        self.low_c[BIQ_RESO] = 0.55495813 * low_q;
        biq_k = f64::tan(std::f64::consts::PI * self.high_a[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + biq_k / self.high_a[BIQ_RESO] + biq_k * biq_k);
        self.high_a[BIQ_A0] = biq_k * biq_k * norm;
        self.high_a[BIQ_A1] = 2.0 * self.high_a[BIQ_A0];
        self.high_a[BIQ_A2] = self.high_a[BIQ_A0];
        self.high_a[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.high_a[BIQ_B2] = (1.0 - biq_k / self.high_a[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.high_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.high_b[BIQ_RESO] + biq_k * biq_k);
        self.high_b[BIQ_A0] = biq_k * biq_k * norm;
        self.high_b[BIQ_A1] = 2.0 * self.high_b[BIQ_A0];
        self.high_b[BIQ_A2] = self.high_b[BIQ_A0];
        self.high_b[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.high_b[BIQ_B2] = (1.0 - biq_k / self.high_b[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.high_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.high_c[BIQ_RESO] + biq_k * biq_k);
        self.high_c[BIQ_A0] = biq_k * biq_k * norm;
        self.high_c[BIQ_A1] = 2.0 * self.high_c[BIQ_A0];
        self.high_c[BIQ_A2] = self.high_c[BIQ_A0];
        self.high_c[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.high_c[BIQ_B2] = (1.0 - biq_k / self.high_c[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.mid_a[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.mid_a[BIQ_RESO] + biq_k * biq_k);
        self.mid_a[BIQ_A0] = biq_k * biq_k * norm;
        self.mid_a[BIQ_A1] = 2.0 * self.mid_a[BIQ_A0];
        self.mid_a[BIQ_A2] = self.mid_a[BIQ_A0];
        self.mid_a[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.mid_a[BIQ_B2] = (1.0 - biq_k / self.mid_a[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.mid_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.mid_b[BIQ_RESO] + biq_k * biq_k);
        self.mid_b[BIQ_A0] = biq_k * biq_k * norm;
        self.mid_b[BIQ_A1] = 2.0 * self.mid_b[BIQ_A0];
        self.mid_b[BIQ_A2] = self.mid_b[BIQ_A0];
        self.mid_b[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.mid_b[BIQ_B2] = (1.0 - biq_k / self.mid_b[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.mid_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.mid_c[BIQ_RESO] + biq_k * biq_k);
        self.mid_c[BIQ_A0] = biq_k * biq_k * norm;
        self.mid_c[BIQ_A1] = 2.0 * self.mid_c[BIQ_A0];
        self.mid_c[BIQ_A2] = self.mid_c[BIQ_A0];
        self.mid_c[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.mid_c[BIQ_B2] = (1.0 - biq_k / self.mid_c[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.low_a[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.low_a[BIQ_RESO] + biq_k * biq_k);
        self.low_a[BIQ_A0] = biq_k * biq_k * norm;
        self.low_a[BIQ_A1] = 2.0 * self.low_a[BIQ_A0];
        self.low_a[BIQ_A2] = self.low_a[BIQ_A0];
        self.low_a[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.low_a[BIQ_B2] = (1.0 - biq_k / self.low_a[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.low_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.low_b[BIQ_RESO] + biq_k * biq_k);
        self.low_b[BIQ_A0] = biq_k * biq_k * norm;
        self.low_b[BIQ_A1] = 2.0 * self.low_b[BIQ_A0];
        self.low_b[BIQ_A2] = self.low_b[BIQ_A0];
        self.low_b[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.low_b[BIQ_B2] = (1.0 - biq_k / self.low_b[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.low_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.low_c[BIQ_RESO] + biq_k * biq_k);
        self.low_c[BIQ_A0] = biq_k * biq_k * norm;
        self.low_c[BIQ_A1] = 2.0 * self.low_c[BIQ_A0];
        self.low_c[BIQ_A2] = self.low_c[BIQ_A0];
        self.low_c[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.low_c[BIQ_B2] = (1.0 - biq_k / self.low_c[BIQ_RESO] + biq_k * biq_k) * norm;
        let bez_c_thresh = f64::powf(1.0 - f64::from(control_thresh), 6.0) * 8.0;
        let mut bez_rez: f64 =
            f64::powf(1.0 - f64::from(control_thresh), 12.360679774997898) / overallscale;
        bez_rez = bez_rez.clamp(1e-05, 1.0);
        let mut stepped: i32 = 999999;
        if bez_rez > 1e-06 {
            stepped = (1.0 / bez_rez) as i32;
        }
        bez_rez = 0.99999999 / f64::from(stepped);
        let bez_trim: f64 = 1.0 - bez_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let mut slo_rez = f64::powf(1.0 - f64::from(control_thresh), 10.0) / overallscale;
        slo_rez = slo_rez.clamp(1e-05, 1.0);
        stepped = 999999;
        if slo_rez > 1e-06 {
            stepped = (1.0 / slo_rez) as i32;
        }
        slo_rez = 0.99999999 / f64::from(stepped);
        let slo_trim: f64 = 1.0 - slo_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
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
            let mut treble_l: f64 = input_sample_l;
            let mut out_sample: f64 = treble_l * self.high_a[BIQ_A0] + self.high_a[BIQ_S_L1];
            self.high_a[BIQ_S_L1] = treble_l * self.high_a[BIQ_A1]
                - out_sample * self.high_a[BIQ_B1]
                + self.high_a[BIQ_S_L2];
            self.high_a[BIQ_S_L2] =
                treble_l * self.high_a[BIQ_A2] - out_sample * self.high_a[BIQ_B2];
            let mut highmid_l: f64 = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_a[BIQ_A0] + self.mid_a[BIQ_S_L1];
            self.mid_a[BIQ_S_L1] = highmid_l * self.mid_a[BIQ_A1] - out_sample * self.mid_a[BIQ_B1]
                + self.mid_a[BIQ_S_L2];
            self.mid_a[BIQ_S_L2] = highmid_l * self.mid_a[BIQ_A2] - out_sample * self.mid_a[BIQ_B2];
            let mut lowmid_l: f64 = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_a[BIQ_A0] + self.low_a[BIQ_S_L1];
            self.low_a[BIQ_S_L1] = lowmid_l * self.low_a[BIQ_A1] - out_sample * self.low_a[BIQ_B1]
                + self.low_a[BIQ_S_L2];
            self.low_a[BIQ_S_L2] = lowmid_l * self.low_a[BIQ_A2] - out_sample * self.low_a[BIQ_B2];
            let mut bass_l: f64 = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            out_sample = treble_l * self.high_b[BIQ_A0] + self.high_b[BIQ_S_L1];
            self.high_b[BIQ_S_L1] = treble_l * self.high_b[BIQ_A1]
                - out_sample * self.high_b[BIQ_B1]
                + self.high_b[BIQ_S_L2];
            self.high_b[BIQ_S_L2] =
                treble_l * self.high_b[BIQ_A2] - out_sample * self.high_b[BIQ_B2];
            highmid_l = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_b[BIQ_A0] + self.mid_b[BIQ_S_L1];
            self.mid_b[BIQ_S_L1] = highmid_l * self.mid_b[BIQ_A1] - out_sample * self.mid_b[BIQ_B1]
                + self.mid_b[BIQ_S_L2];
            self.mid_b[BIQ_S_L2] = highmid_l * self.mid_b[BIQ_A2] - out_sample * self.mid_b[BIQ_B2];
            lowmid_l = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_b[BIQ_A0] + self.low_b[BIQ_S_L1];
            self.low_b[BIQ_S_L1] = lowmid_l * self.low_b[BIQ_A1] - out_sample * self.low_b[BIQ_B1]
                + self.low_b[BIQ_S_L2];
            self.low_b[BIQ_S_L2] = lowmid_l * self.low_b[BIQ_A2] - out_sample * self.low_b[BIQ_B2];
            bass_l = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            out_sample = treble_l * self.high_c[BIQ_A0] + self.high_c[BIQ_S_L1];
            self.high_c[BIQ_S_L1] = treble_l * self.high_c[BIQ_A1]
                - out_sample * self.high_c[BIQ_B1]
                + self.high_c[BIQ_S_L2];
            self.high_c[BIQ_S_L2] =
                treble_l * self.high_c[BIQ_A2] - out_sample * self.high_c[BIQ_B2];
            highmid_l = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_c[BIQ_A0] + self.mid_c[BIQ_S_L1];
            self.mid_c[BIQ_S_L1] = highmid_l * self.mid_c[BIQ_A1] - out_sample * self.mid_c[BIQ_B1]
                + self.mid_c[BIQ_S_L2];
            self.mid_c[BIQ_S_L2] = highmid_l * self.mid_c[BIQ_A2] - out_sample * self.mid_c[BIQ_B2];
            lowmid_l = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_c[BIQ_A0] + self.low_c[BIQ_S_L1];
            self.low_c[BIQ_S_L1] = lowmid_l * self.low_c[BIQ_A1] - out_sample * self.low_c[BIQ_B1]
                + self.low_c[BIQ_S_L2];
            self.low_c[BIQ_S_L2] = lowmid_l * self.low_c[BIQ_A2] - out_sample * self.low_c[BIQ_B2];
            bass_l = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            self.high_liir = self.high_liir * high_coef + treble_l * (1.0 - high_coef);
            highmid_l = self.high_liir;
            treble_l -= highmid_l;
            self.mid_liir = self.mid_liir * mid_coef + highmid_l * (1.0 - mid_coef);
            lowmid_l = self.mid_liir;
            highmid_l -= lowmid_l;
            self.low_liir = self.low_liir * low_coef + lowmid_l * (1.0 - low_coef);
            bass_l = self.low_liir;
            lowmid_l -= bass_l;
            input_sample_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            let mut treble_r: f64 = input_sample_r;
            out_sample = treble_r * self.high_a[BIQ_A0] + self.high_a[BIQ_S_R1];
            self.high_a[BIQ_S_R1] = treble_r * self.high_a[BIQ_A1]
                - out_sample * self.high_a[BIQ_B1]
                + self.high_a[BIQ_S_R2];
            self.high_a[BIQ_S_R2] =
                treble_r * self.high_a[BIQ_A2] - out_sample * self.high_a[BIQ_B2];
            let mut highmid_r: f64 = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_a[BIQ_A0] + self.mid_a[BIQ_S_R1];
            self.mid_a[BIQ_S_R1] = highmid_r * self.mid_a[BIQ_A1] - out_sample * self.mid_a[BIQ_B1]
                + self.mid_a[BIQ_S_R2];
            self.mid_a[BIQ_S_R2] = highmid_r * self.mid_a[BIQ_A2] - out_sample * self.mid_a[BIQ_B2];
            let mut lowmid_r: f64 = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_a[BIQ_A0] + self.low_a[BIQ_S_R1];
            self.low_a[BIQ_S_R1] = lowmid_r * self.low_a[BIQ_A1] - out_sample * self.low_a[BIQ_B1]
                + self.low_a[BIQ_S_R2];
            self.low_a[BIQ_S_R2] = lowmid_r * self.low_a[BIQ_A2] - out_sample * self.low_a[BIQ_B2];
            let mut bass_r: f64 = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            out_sample = treble_r * self.high_b[BIQ_A0] + self.high_b[BIQ_S_R1];
            self.high_b[BIQ_S_R1] = treble_r * self.high_b[BIQ_A1]
                - out_sample * self.high_b[BIQ_B1]
                + self.high_b[BIQ_S_R2];
            self.high_b[BIQ_S_R2] =
                treble_r * self.high_b[BIQ_A2] - out_sample * self.high_b[BIQ_B2];
            highmid_r = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_b[BIQ_A0] + self.mid_b[BIQ_S_R1];
            self.mid_b[BIQ_S_R1] = highmid_r * self.mid_b[BIQ_A1] - out_sample * self.mid_b[BIQ_B1]
                + self.mid_b[BIQ_S_R2];
            self.mid_b[BIQ_S_R2] = highmid_r * self.mid_b[BIQ_A2] - out_sample * self.mid_b[BIQ_B2];
            lowmid_r = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_b[BIQ_A0] + self.low_b[BIQ_S_R1];
            self.low_b[BIQ_S_R1] = lowmid_r * self.low_b[BIQ_A1] - out_sample * self.low_b[BIQ_B1]
                + self.low_b[BIQ_S_R2];
            self.low_b[BIQ_S_R2] = lowmid_r * self.low_b[BIQ_A2] - out_sample * self.low_b[BIQ_B2];
            bass_r = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            out_sample = treble_r * self.high_c[BIQ_A0] + self.high_c[BIQ_S_R1];
            self.high_c[BIQ_S_R1] = treble_r * self.high_c[BIQ_A1]
                - out_sample * self.high_c[BIQ_B1]
                + self.high_c[BIQ_S_R2];
            self.high_c[BIQ_S_R2] =
                treble_r * self.high_c[BIQ_A2] - out_sample * self.high_c[BIQ_B2];
            highmid_r = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_c[BIQ_A0] + self.mid_c[BIQ_S_R1];
            self.mid_c[BIQ_S_R1] = highmid_r * self.mid_c[BIQ_A1] - out_sample * self.mid_c[BIQ_B1]
                + self.mid_c[BIQ_S_R2];
            self.mid_c[BIQ_S_R2] = highmid_r * self.mid_c[BIQ_A2] - out_sample * self.mid_c[BIQ_B2];
            lowmid_r = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_c[BIQ_A0] + self.low_c[BIQ_S_R1];
            self.low_c[BIQ_S_R1] = lowmid_r * self.low_c[BIQ_A1] - out_sample * self.low_c[BIQ_B1]
                + self.low_c[BIQ_S_R2];
            self.low_c[BIQ_S_R2] = lowmid_r * self.low_c[BIQ_A2] - out_sample * self.low_c[BIQ_B2];
            bass_r = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            self.high_riir = self.high_riir * high_coef + treble_r * (1.0 - high_coef);
            highmid_r = self.high_riir;
            treble_r -= highmid_r;
            self.mid_riir = self.mid_riir * mid_coef + highmid_r * (1.0 - mid_coef);
            lowmid_r = self.mid_riir;
            highmid_r -= lowmid_r;
            self.low_riir = self.low_riir * low_coef + lowmid_r * (1.0 - low_coef);
            bass_r = self.low_riir;
            lowmid_r -= bass_r;
            input_sample_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            if bez_c_thresh > 0.0 {
                input_sample_l *= bez_c_thresh * 0.5 + 1.0;
                input_sample_r *= bez_c_thresh * 0.5 + 1.0;
            }
            self.bez_comp_f[BEZ_CYCLE] += bez_rez;
            self.bez_comp_f[BEZ_SAMP_L] += f64::abs(input_sample_l) * bez_rez;
            self.bez_comp_f[BEZ_SAMP_R] += f64::abs(input_sample_r) * bez_rez;
            self.bez_max_f = f64::max(
                self.bez_max_f,
                f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)),
            );
            if self.bez_comp_f[BEZ_CYCLE] > bez_trim {
                self.bez_comp_f[BEZ_CYCLE] = 0.0;
                self.bez_comp_f[BEZ_CL] = self.bez_comp_f[BEZ_BL];
                self.bez_comp_f[BEZ_BL] = self.bez_comp_f[BEZ_AL];
                self.bez_comp_f[BEZ_AL] = self.bez_comp_f[BEZ_SAMP_L];
                self.bez_comp_f[BEZ_SAMP_L] = 0.0;
                self.bez_comp_f[BEZ_CR] = self.bez_comp_f[BEZ_BR];
                self.bez_comp_f[BEZ_BR] = self.bez_comp_f[BEZ_AR];
                self.bez_comp_f[BEZ_AR] = self.bez_comp_f[BEZ_SAMP_R];
                self.bez_comp_f[BEZ_SAMP_R] = 0.0;
                self.bez_max_f = 0.0;
            }
            self.bez_comp_s[BEZ_CYCLE] += slo_rez;
            self.bez_comp_s[BEZ_SAMP_L] += f64::abs(input_sample_l) * slo_rez;
            self.bez_comp_s[BEZ_SAMP_R] += f64::abs(input_sample_r) * slo_rez;
            if self.bez_comp_s[BEZ_CYCLE] > slo_trim {
                self.bez_comp_s[BEZ_CYCLE] = 0.0;
                self.bez_comp_s[BEZ_CL] = self.bez_comp_s[BEZ_BL];
                self.bez_comp_s[BEZ_BL] = self.bez_comp_s[BEZ_AL];
                self.bez_comp_s[BEZ_AL] = self.bez_comp_s[BEZ_SAMP_L];
                self.bez_comp_s[BEZ_SAMP_L] = 0.0;
                self.bez_comp_s[BEZ_CR] = self.bez_comp_s[BEZ_BR];
                self.bez_comp_s[BEZ_BR] = self.bez_comp_s[BEZ_AR];
                self.bez_comp_s[BEZ_AR] = self.bez_comp_s[BEZ_SAMP_R];
                self.bez_comp_s[BEZ_SAMP_R] = 0.0;
            }
            let mut x_: f64 = self.bez_comp_f[BEZ_CYCLE];
            let cbafl: f64 = (self.bez_comp_f[BEZ_BL]
                + self.bez_comp_f[BEZ_CL] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_f[BEZ_BL] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_f[BEZ_AL] * x_ * x_)
                * 0.5;
            let cbafr: f64 = (self.bez_comp_f[BEZ_BR]
                + self.bez_comp_f[BEZ_CR] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_f[BEZ_BR] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_f[BEZ_AR] * x_ * x_)
                * 0.5;
            x_ = self.bez_comp_s[BEZ_CYCLE];
            let cbasl: f64 = (self.bez_comp_s[BEZ_BL]
                + self.bez_comp_s[BEZ_CL] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_s[BEZ_BL] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_s[BEZ_AL] * x_ * x_)
                * 0.5;
            let cbasr: f64 = (self.bez_comp_s[BEZ_BR]
                + self.bez_comp_s[BEZ_CR] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_s[BEZ_BR] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_s[BEZ_AR] * x_ * x_)
                * 0.5;
            let mut cba_max: f64 = f64::max(cbasl, cbafl);
            if cba_max > 0.0 {
                cba_max = 1.0 / cba_max;
            }
            let mut cba_fade: f64 = (cbasl * -cba_max + cbafl * cba_max + 1.0) * 0.5;
            if bez_c_thresh > 0.0 {
                input_sample_l *= 1.0
                    - f64::min(
                        (cbasl * (1.0 - cba_fade) + cbafl * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            }
            cba_max = f64::max(cbasr, cbafr);
            if cba_max > 0.0 {
                cba_max = 1.0 / cba_max;
            }
            cba_fade = (cbasr * -cba_max + cbafr * cba_max + 1.0) * 0.5;
            if bez_c_thresh > 0.0 {
                input_sample_r *= 1.0
                    - f64::min(
                        (cbasr * (1.0 - cba_fade) + cbafr * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            }
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let gain: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            input_sample_l *= gain;
            input_sample_r *= gain;
            let mut noise: f64 = 1.0 - f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.076;
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.9085097 * noise + input_sample_l * (1.0 - noise);
                } else {
                    self.last_sample_l = 0.94;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9085097 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.9085097 * noise + self.last_sample_l * (1.0 - noise);
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.9085097 * noise + input_sample_l * (1.0 - noise);
                } else {
                    self.last_sample_l = -0.94;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9085097 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.9085097 * noise + self.last_sample_l * (1.0 - noise);
            }
            self.slew_l[i32::wrapping_mul(spacing, 2) as usize] =
                f64::abs(self.last_sample_l - input_sample_l);
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x > 0 {
                    self.slew_l[(x - 1) as usize] = self.slew_l[x as usize];
                    x -= 1;
                }
            }
            self.intermediate_l[spacing as usize] = input_sample_l;
            input_sample_l = self.last_sample_l;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
            if self.was_pos_clip_l || self.was_neg_clip_l {
                {
                    let mut x: i32 = spacing;
                    while x > 0 {
                        self.last_sample_l += self.intermediate_l[x as usize];
                        x -= 1;
                    }
                }
                self.last_sample_l /= f64::from(spacing);
            }
            let mut final_slew: f64 = 0.0;
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x >= 0 {
                    if final_slew < self.slew_l[x as usize] {
                        final_slew = self.slew_l[x as usize];
                    }
                    x -= 1;
                }
            }
            let mut postclip: f64 = 0.94 / (1.0 + final_slew * 1.3986013);
            if input_sample_l > postclip {
                input_sample_l = postclip;
            }
            if input_sample_l < -postclip {
                input_sample_l = -postclip;
            }
            noise = 1.0 - f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.076;
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.9085097 * noise + input_sample_r * (1.0 - noise);
                } else {
                    self.last_sample_r = 0.94;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9085097 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.9085097 * noise + self.last_sample_r * (1.0 - noise);
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.9085097 * noise + input_sample_r * (1.0 - noise);
                } else {
                    self.last_sample_r = -0.94;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9085097 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.9085097 * noise + self.last_sample_r * (1.0 - noise);
            }
            self.slew_r[i32::wrapping_mul(spacing, 2) as usize] =
                f64::abs(self.last_sample_r - input_sample_r);
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x > 0 {
                    self.slew_r[(x - 1) as usize] = self.slew_r[x as usize];
                    x -= 1;
                }
            }
            self.intermediate_r[spacing as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            if self.was_pos_clip_r || self.was_neg_clip_r {
                {
                    let mut x: i32 = spacing;
                    while x > 0 {
                        self.last_sample_r += self.intermediate_r[x as usize];
                        x -= 1;
                    }
                }
                self.last_sample_r /= f64::from(spacing);
            }
            final_slew = 0.0;
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x >= 0 {
                    if final_slew < self.slew_r[x as usize] {
                        final_slew = self.slew_r[x as usize];
                    }
                    x -= 1;
                }
            }
            postclip = 0.94 / (1.0 + final_slew * 1.3986013);
            if input_sample_r > postclip {
                input_sample_r = postclip;
            }
            if input_sample_r < -postclip {
                input_sample_r = -postclip;
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            crate::noise::decorrelate(self.noise.left, &mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_high = params[0];
        let control_h_mid = params[1];
        let control_l_mid = params[2];
        let control_bass = params[3];
        let control_high_f = params[4];
        let control_h_mid_f = params[5];
        let control_l_mid_f = params[6];
        let control_bass_f = params[7];
        let control_thresh = params[8];
        let control_fader = params[9];
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale * 2.0) as i32;
        spacing = spacing.clamp(2, 32);
        let mut treble_gain = (f64::from(control_high) - 0.5) * 2.0;
        treble_gain = 1.0 + treble_gain * f64::abs(treble_gain) * f64::abs(treble_gain);
        let mut highmid_gain = (f64::from(control_h_mid) - 0.5) * 2.0;
        highmid_gain = 1.0 + highmid_gain * f64::abs(highmid_gain) * f64::abs(highmid_gain);
        let mut lowmid_gain = (f64::from(control_l_mid) - 0.5) * 2.0;
        lowmid_gain = 1.0 + lowmid_gain * f64::abs(lowmid_gain) * f64::abs(lowmid_gain);
        let mut bass_gain = (f64::from(control_bass) - 0.5) * 2.0;
        bass_gain = 1.0 + bass_gain * f64::abs(bass_gain) * f64::abs(bass_gain);
        let treble_ref = f64::from(control_high_f) - 0.5;
        let highmid_ref = f64::from(control_h_mid_f) - 0.5;
        let lowmid_ref = f64::from(control_l_mid_f) - 0.5;
        let bass_ref = f64::from(control_bass_f) - 0.5;
        let high_f: f64 = 0.75 + (treble_ref + treble_ref + treble_ref + highmid_ref) * 0.125;
        let bass_f: f64 = 0.25 + (lowmid_ref + bass_ref + bass_ref + bass_ref) * 0.125;
        let mid_f: f64 = high_f * 0.5 + bass_f * 0.5 + (highmid_ref + lowmid_ref) * 0.125;
        let high_q: f64 = (1.0 + (highmid_ref - treble_ref)).clamp(0.125, 4.0);
        let mid_q: f64 = (1.0 + (lowmid_ref - highmid_ref)).clamp(0.125, 4.0);
        let low_q: f64 = (1.0 + (bass_ref - lowmid_ref)).clamp(0.125, 4.0);
        self.high_a[BIQ_FREQ] = f64::powf(high_f, 3.0) * 20000.0 / sample_rate;
        self.high_c[BIQ_FREQ] = {
            self.high_b[BIQ_FREQ] = {
                self.high_a[BIQ_FREQ] = self.high_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.high_a[BIQ_FREQ]
            };
            self.high_b[BIQ_FREQ]
        };
        let high_freq = f64::powf(high_f, 3.0) * 20000.0;
        let mut omega: f64 = 2.0 * std::f64::consts::PI * (high_freq / sample_rate);
        let mut biq_k: f64 = 2.0 - f64::cos(omega);
        let high_coef: f64 = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
        self.high_a[BIQ_RESO] = 2.2469796 * high_q;
        self.high_b[BIQ_RESO] = 0.80193774 * high_q;
        self.high_c[BIQ_RESO] = 0.55495813 * high_q;
        self.mid_a[BIQ_FREQ] = f64::powf(mid_f, 3.0) * 20000.0 / sample_rate;
        self.mid_c[BIQ_FREQ] = {
            self.mid_b[BIQ_FREQ] = {
                self.mid_a[BIQ_FREQ] = self.mid_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.mid_a[BIQ_FREQ]
            };
            self.mid_b[BIQ_FREQ]
        };
        let mid_freq = f64::powf(mid_f, 3.0) * 20000.0;
        omega = 2.0 * std::f64::consts::PI * (mid_freq / sample_rate);
        biq_k = 2.0 - f64::cos(omega);
        let mid_coef: f64 = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
        self.mid_a[BIQ_RESO] = 2.2469796 * mid_q;
        self.mid_b[BIQ_RESO] = 0.80193774 * mid_q;
        self.mid_c[BIQ_RESO] = 0.55495813 * mid_q;
        self.low_a[BIQ_FREQ] = f64::powf(bass_f, 3.0) * 20000.0 / sample_rate;
        self.low_c[BIQ_FREQ] = {
            self.low_b[BIQ_FREQ] = {
                self.low_a[BIQ_FREQ] = self.low_a[BIQ_FREQ].clamp(0.00025, 0.4999);
                self.low_a[BIQ_FREQ]
            };
            self.low_b[BIQ_FREQ]
        };
        let low_freq = f64::powf(bass_f, 3.0) * 20000.0;
        omega = 2.0 * std::f64::consts::PI * (low_freq / sample_rate);
        biq_k = 2.0 - f64::cos(omega);
        let low_coef: f64 = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
        self.low_a[BIQ_RESO] = 2.2469796 * low_q;
        self.low_b[BIQ_RESO] = 0.80193774 * low_q;
        self.low_c[BIQ_RESO] = 0.55495813 * low_q;
        biq_k = f64::tan(std::f64::consts::PI * self.high_a[BIQ_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + biq_k / self.high_a[BIQ_RESO] + biq_k * biq_k);
        self.high_a[BIQ_A0] = biq_k * biq_k * norm;
        self.high_a[BIQ_A1] = 2.0 * self.high_a[BIQ_A0];
        self.high_a[BIQ_A2] = self.high_a[BIQ_A0];
        self.high_a[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.high_a[BIQ_B2] = (1.0 - biq_k / self.high_a[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.high_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.high_b[BIQ_RESO] + biq_k * biq_k);
        self.high_b[BIQ_A0] = biq_k * biq_k * norm;
        self.high_b[BIQ_A1] = 2.0 * self.high_b[BIQ_A0];
        self.high_b[BIQ_A2] = self.high_b[BIQ_A0];
        self.high_b[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.high_b[BIQ_B2] = (1.0 - biq_k / self.high_b[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.high_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.high_c[BIQ_RESO] + biq_k * biq_k);
        self.high_c[BIQ_A0] = biq_k * biq_k * norm;
        self.high_c[BIQ_A1] = 2.0 * self.high_c[BIQ_A0];
        self.high_c[BIQ_A2] = self.high_c[BIQ_A0];
        self.high_c[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.high_c[BIQ_B2] = (1.0 - biq_k / self.high_c[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.mid_a[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.mid_a[BIQ_RESO] + biq_k * biq_k);
        self.mid_a[BIQ_A0] = biq_k * biq_k * norm;
        self.mid_a[BIQ_A1] = 2.0 * self.mid_a[BIQ_A0];
        self.mid_a[BIQ_A2] = self.mid_a[BIQ_A0];
        self.mid_a[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.mid_a[BIQ_B2] = (1.0 - biq_k / self.mid_a[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.mid_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.mid_b[BIQ_RESO] + biq_k * biq_k);
        self.mid_b[BIQ_A0] = biq_k * biq_k * norm;
        self.mid_b[BIQ_A1] = 2.0 * self.mid_b[BIQ_A0];
        self.mid_b[BIQ_A2] = self.mid_b[BIQ_A0];
        self.mid_b[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.mid_b[BIQ_B2] = (1.0 - biq_k / self.mid_b[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.mid_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.mid_c[BIQ_RESO] + biq_k * biq_k);
        self.mid_c[BIQ_A0] = biq_k * biq_k * norm;
        self.mid_c[BIQ_A1] = 2.0 * self.mid_c[BIQ_A0];
        self.mid_c[BIQ_A2] = self.mid_c[BIQ_A0];
        self.mid_c[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.mid_c[BIQ_B2] = (1.0 - biq_k / self.mid_c[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.low_a[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.low_a[BIQ_RESO] + biq_k * biq_k);
        self.low_a[BIQ_A0] = biq_k * biq_k * norm;
        self.low_a[BIQ_A1] = 2.0 * self.low_a[BIQ_A0];
        self.low_a[BIQ_A2] = self.low_a[BIQ_A0];
        self.low_a[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.low_a[BIQ_B2] = (1.0 - biq_k / self.low_a[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.low_b[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.low_b[BIQ_RESO] + biq_k * biq_k);
        self.low_b[BIQ_A0] = biq_k * biq_k * norm;
        self.low_b[BIQ_A1] = 2.0 * self.low_b[BIQ_A0];
        self.low_b[BIQ_A2] = self.low_b[BIQ_A0];
        self.low_b[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.low_b[BIQ_B2] = (1.0 - biq_k / self.low_b[BIQ_RESO] + biq_k * biq_k) * norm;
        biq_k = f64::tan(std::f64::consts::PI * self.low_c[BIQ_FREQ]);
        norm = 1.0 / (1.0 + biq_k / self.low_c[BIQ_RESO] + biq_k * biq_k);
        self.low_c[BIQ_A0] = biq_k * biq_k * norm;
        self.low_c[BIQ_A1] = 2.0 * self.low_c[BIQ_A0];
        self.low_c[BIQ_A2] = self.low_c[BIQ_A0];
        self.low_c[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
        self.low_c[BIQ_B2] = (1.0 - biq_k / self.low_c[BIQ_RESO] + biq_k * biq_k) * norm;
        let bez_c_thresh = f64::powf(1.0 - f64::from(control_thresh), 6.0) * 8.0;
        let mut bez_rez: f64 =
            f64::powf(1.0 - f64::from(control_thresh), 12.360679774997898) / overallscale;
        bez_rez = bez_rez.clamp(1e-05, 1.0);
        let mut stepped: i32 = 999999;
        if bez_rez > 1e-06 {
            stepped = (1.0 / bez_rez) as i32;
        }
        bez_rez = 0.99999999 / f64::from(stepped);
        let bez_trim: f64 = 1.0 - bez_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let mut slo_rez = f64::powf(1.0 - f64::from(control_thresh), 10.0) / overallscale;
        slo_rez = slo_rez.clamp(1e-05, 1.0);
        stepped = 999999;
        if slo_rez > 1e-06 {
            stepped = (1.0 / slo_rez) as i32;
        }
        slo_rez = 0.99999999 / f64::from(stepped);
        let slo_trim: f64 = 1.0 - slo_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut treble_l: f64 = input_sample_l;
            let mut out_sample: f64 = treble_l * self.high_a[BIQ_A0] + self.high_a[BIQ_S_L1];
            self.high_a[BIQ_S_L1] = treble_l * self.high_a[BIQ_A1]
                - out_sample * self.high_a[BIQ_B1]
                + self.high_a[BIQ_S_L2];
            self.high_a[BIQ_S_L2] =
                treble_l * self.high_a[BIQ_A2] - out_sample * self.high_a[BIQ_B2];
            let mut highmid_l: f64 = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_a[BIQ_A0] + self.mid_a[BIQ_S_L1];
            self.mid_a[BIQ_S_L1] = highmid_l * self.mid_a[BIQ_A1] - out_sample * self.mid_a[BIQ_B1]
                + self.mid_a[BIQ_S_L2];
            self.mid_a[BIQ_S_L2] = highmid_l * self.mid_a[BIQ_A2] - out_sample * self.mid_a[BIQ_B2];
            let mut lowmid_l: f64 = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_a[BIQ_A0] + self.low_a[BIQ_S_L1];
            self.low_a[BIQ_S_L1] = lowmid_l * self.low_a[BIQ_A1] - out_sample * self.low_a[BIQ_B1]
                + self.low_a[BIQ_S_L2];
            self.low_a[BIQ_S_L2] = lowmid_l * self.low_a[BIQ_A2] - out_sample * self.low_a[BIQ_B2];
            let mut bass_l: f64 = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            out_sample = treble_l * self.high_b[BIQ_A0] + self.high_b[BIQ_S_L1];
            self.high_b[BIQ_S_L1] = treble_l * self.high_b[BIQ_A1]
                - out_sample * self.high_b[BIQ_B1]
                + self.high_b[BIQ_S_L2];
            self.high_b[BIQ_S_L2] =
                treble_l * self.high_b[BIQ_A2] - out_sample * self.high_b[BIQ_B2];
            highmid_l = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_b[BIQ_A0] + self.mid_b[BIQ_S_L1];
            self.mid_b[BIQ_S_L1] = highmid_l * self.mid_b[BIQ_A1] - out_sample * self.mid_b[BIQ_B1]
                + self.mid_b[BIQ_S_L2];
            self.mid_b[BIQ_S_L2] = highmid_l * self.mid_b[BIQ_A2] - out_sample * self.mid_b[BIQ_B2];
            lowmid_l = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_b[BIQ_A0] + self.low_b[BIQ_S_L1];
            self.low_b[BIQ_S_L1] = lowmid_l * self.low_b[BIQ_A1] - out_sample * self.low_b[BIQ_B1]
                + self.low_b[BIQ_S_L2];
            self.low_b[BIQ_S_L2] = lowmid_l * self.low_b[BIQ_A2] - out_sample * self.low_b[BIQ_B2];
            bass_l = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            out_sample = treble_l * self.high_c[BIQ_A0] + self.high_c[BIQ_S_L1];
            self.high_c[BIQ_S_L1] = treble_l * self.high_c[BIQ_A1]
                - out_sample * self.high_c[BIQ_B1]
                + self.high_c[BIQ_S_L2];
            self.high_c[BIQ_S_L2] =
                treble_l * self.high_c[BIQ_A2] - out_sample * self.high_c[BIQ_B2];
            highmid_l = out_sample;
            treble_l -= highmid_l;
            out_sample = highmid_l * self.mid_c[BIQ_A0] + self.mid_c[BIQ_S_L1];
            self.mid_c[BIQ_S_L1] = highmid_l * self.mid_c[BIQ_A1] - out_sample * self.mid_c[BIQ_B1]
                + self.mid_c[BIQ_S_L2];
            self.mid_c[BIQ_S_L2] = highmid_l * self.mid_c[BIQ_A2] - out_sample * self.mid_c[BIQ_B2];
            lowmid_l = out_sample;
            highmid_l -= lowmid_l;
            out_sample = lowmid_l * self.low_c[BIQ_A0] + self.low_c[BIQ_S_L1];
            self.low_c[BIQ_S_L1] = lowmid_l * self.low_c[BIQ_A1] - out_sample * self.low_c[BIQ_B1]
                + self.low_c[BIQ_S_L2];
            self.low_c[BIQ_S_L2] = lowmid_l * self.low_c[BIQ_A2] - out_sample * self.low_c[BIQ_B2];
            bass_l = out_sample;
            lowmid_l -= bass_l;
            treble_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            self.high_liir = self.high_liir * high_coef + treble_l * (1.0 - high_coef);
            highmid_l = self.high_liir;
            treble_l -= highmid_l;
            self.mid_liir = self.mid_liir * mid_coef + highmid_l * (1.0 - mid_coef);
            lowmid_l = self.mid_liir;
            highmid_l -= lowmid_l;
            self.low_liir = self.low_liir * low_coef + lowmid_l * (1.0 - low_coef);
            bass_l = self.low_liir;
            lowmid_l -= bass_l;
            input_sample_l = bass_l * bass_gain
                + lowmid_l * lowmid_gain
                + highmid_l * highmid_gain
                + treble_l * treble_gain;
            let mut treble_r: f64 = input_sample_r;
            out_sample = treble_r * self.high_a[BIQ_A0] + self.high_a[BIQ_S_R1];
            self.high_a[BIQ_S_R1] = treble_r * self.high_a[BIQ_A1]
                - out_sample * self.high_a[BIQ_B1]
                + self.high_a[BIQ_S_R2];
            self.high_a[BIQ_S_R2] =
                treble_r * self.high_a[BIQ_A2] - out_sample * self.high_a[BIQ_B2];
            let mut highmid_r: f64 = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_a[BIQ_A0] + self.mid_a[BIQ_S_R1];
            self.mid_a[BIQ_S_R1] = highmid_r * self.mid_a[BIQ_A1] - out_sample * self.mid_a[BIQ_B1]
                + self.mid_a[BIQ_S_R2];
            self.mid_a[BIQ_S_R2] = highmid_r * self.mid_a[BIQ_A2] - out_sample * self.mid_a[BIQ_B2];
            let mut lowmid_r: f64 = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_a[BIQ_A0] + self.low_a[BIQ_S_R1];
            self.low_a[BIQ_S_R1] = lowmid_r * self.low_a[BIQ_A1] - out_sample * self.low_a[BIQ_B1]
                + self.low_a[BIQ_S_R2];
            self.low_a[BIQ_S_R2] = lowmid_r * self.low_a[BIQ_A2] - out_sample * self.low_a[BIQ_B2];
            let mut bass_r: f64 = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            out_sample = treble_r * self.high_b[BIQ_A0] + self.high_b[BIQ_S_R1];
            self.high_b[BIQ_S_R1] = treble_r * self.high_b[BIQ_A1]
                - out_sample * self.high_b[BIQ_B1]
                + self.high_b[BIQ_S_R2];
            self.high_b[BIQ_S_R2] =
                treble_r * self.high_b[BIQ_A2] - out_sample * self.high_b[BIQ_B2];
            highmid_r = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_b[BIQ_A0] + self.mid_b[BIQ_S_R1];
            self.mid_b[BIQ_S_R1] = highmid_r * self.mid_b[BIQ_A1] - out_sample * self.mid_b[BIQ_B1]
                + self.mid_b[BIQ_S_R2];
            self.mid_b[BIQ_S_R2] = highmid_r * self.mid_b[BIQ_A2] - out_sample * self.mid_b[BIQ_B2];
            lowmid_r = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_b[BIQ_A0] + self.low_b[BIQ_S_R1];
            self.low_b[BIQ_S_R1] = lowmid_r * self.low_b[BIQ_A1] - out_sample * self.low_b[BIQ_B1]
                + self.low_b[BIQ_S_R2];
            self.low_b[BIQ_S_R2] = lowmid_r * self.low_b[BIQ_A2] - out_sample * self.low_b[BIQ_B2];
            bass_r = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            out_sample = treble_r * self.high_c[BIQ_A0] + self.high_c[BIQ_S_R1];
            self.high_c[BIQ_S_R1] = treble_r * self.high_c[BIQ_A1]
                - out_sample * self.high_c[BIQ_B1]
                + self.high_c[BIQ_S_R2];
            self.high_c[BIQ_S_R2] =
                treble_r * self.high_c[BIQ_A2] - out_sample * self.high_c[BIQ_B2];
            highmid_r = out_sample;
            treble_r -= highmid_r;
            out_sample = highmid_r * self.mid_c[BIQ_A0] + self.mid_c[BIQ_S_R1];
            self.mid_c[BIQ_S_R1] = highmid_r * self.mid_c[BIQ_A1] - out_sample * self.mid_c[BIQ_B1]
                + self.mid_c[BIQ_S_R2];
            self.mid_c[BIQ_S_R2] = highmid_r * self.mid_c[BIQ_A2] - out_sample * self.mid_c[BIQ_B2];
            lowmid_r = out_sample;
            highmid_r -= lowmid_r;
            out_sample = lowmid_r * self.low_c[BIQ_A0] + self.low_c[BIQ_S_R1];
            self.low_c[BIQ_S_R1] = lowmid_r * self.low_c[BIQ_A1] - out_sample * self.low_c[BIQ_B1]
                + self.low_c[BIQ_S_R2];
            self.low_c[BIQ_S_R2] = lowmid_r * self.low_c[BIQ_A2] - out_sample * self.low_c[BIQ_B2];
            bass_r = out_sample;
            lowmid_r -= bass_r;
            treble_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            self.high_riir = self.high_riir * high_coef + treble_r * (1.0 - high_coef);
            highmid_r = self.high_riir;
            treble_r -= highmid_r;
            self.mid_riir = self.mid_riir * mid_coef + highmid_r * (1.0 - mid_coef);
            lowmid_r = self.mid_riir;
            highmid_r -= lowmid_r;
            self.low_riir = self.low_riir * low_coef + lowmid_r * (1.0 - low_coef);
            bass_r = self.low_riir;
            lowmid_r -= bass_r;
            input_sample_r = bass_r * bass_gain
                + lowmid_r * lowmid_gain
                + highmid_r * highmid_gain
                + treble_r * treble_gain;
            if bez_c_thresh > 0.0 {
                input_sample_l *= bez_c_thresh * 0.5 + 1.0;
                input_sample_r *= bez_c_thresh * 0.5 + 1.0;
            }
            self.bez_comp_f[BEZ_CYCLE] += bez_rez;
            self.bez_comp_f[BEZ_SAMP_L] += f64::abs(input_sample_l) * bez_rez;
            self.bez_comp_f[BEZ_SAMP_R] += f64::abs(input_sample_r) * bez_rez;
            self.bez_max_f = f64::max(
                self.bez_max_f,
                f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)),
            );
            if self.bez_comp_f[BEZ_CYCLE] > bez_trim {
                self.bez_comp_f[BEZ_CYCLE] = 0.0;
                self.bez_comp_f[BEZ_CL] = self.bez_comp_f[BEZ_BL];
                self.bez_comp_f[BEZ_BL] = self.bez_comp_f[BEZ_AL];
                self.bez_comp_f[BEZ_AL] = self.bez_comp_f[BEZ_SAMP_L];
                self.bez_comp_f[BEZ_SAMP_L] = 0.0;
                self.bez_comp_f[BEZ_CR] = self.bez_comp_f[BEZ_BR];
                self.bez_comp_f[BEZ_BR] = self.bez_comp_f[BEZ_AR];
                self.bez_comp_f[BEZ_AR] = self.bez_comp_f[BEZ_SAMP_R];
                self.bez_comp_f[BEZ_SAMP_R] = 0.0;
                self.bez_max_f = 0.0;
            }
            self.bez_comp_s[BEZ_CYCLE] += slo_rez;
            self.bez_comp_s[BEZ_SAMP_L] += f64::abs(input_sample_l) * slo_rez;
            self.bez_comp_s[BEZ_SAMP_R] += f64::abs(input_sample_r) * slo_rez;
            if self.bez_comp_s[BEZ_CYCLE] > slo_trim {
                self.bez_comp_s[BEZ_CYCLE] = 0.0;
                self.bez_comp_s[BEZ_CL] = self.bez_comp_s[BEZ_BL];
                self.bez_comp_s[BEZ_BL] = self.bez_comp_s[BEZ_AL];
                self.bez_comp_s[BEZ_AL] = self.bez_comp_s[BEZ_SAMP_L];
                self.bez_comp_s[BEZ_SAMP_L] = 0.0;
                self.bez_comp_s[BEZ_CR] = self.bez_comp_s[BEZ_BR];
                self.bez_comp_s[BEZ_BR] = self.bez_comp_s[BEZ_AR];
                self.bez_comp_s[BEZ_AR] = self.bez_comp_s[BEZ_SAMP_R];
                self.bez_comp_s[BEZ_SAMP_R] = 0.0;
            }
            let mut x_: f64 = self.bez_comp_f[BEZ_CYCLE];
            let cbafl: f64 = (self.bez_comp_f[BEZ_BL]
                + self.bez_comp_f[BEZ_CL] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_f[BEZ_BL] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_f[BEZ_AL] * x_ * x_)
                * 0.5;
            let cbafr: f64 = (self.bez_comp_f[BEZ_BR]
                + self.bez_comp_f[BEZ_CR] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_f[BEZ_BR] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_f[BEZ_AR] * x_ * x_)
                * 0.5;
            x_ = self.bez_comp_s[BEZ_CYCLE];
            let cbasl: f64 = (self.bez_comp_s[BEZ_BL]
                + self.bez_comp_s[BEZ_CL] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_s[BEZ_BL] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_s[BEZ_AL] * x_ * x_)
                * 0.5;
            let cbasr: f64 = (self.bez_comp_s[BEZ_BR]
                + self.bez_comp_s[BEZ_CR] * (1.0 - x_) * (1.0 - x_)
                + self.bez_comp_s[BEZ_BR] * 2.0 * (1.0 - x_) * x_
                + self.bez_comp_s[BEZ_AR] * x_ * x_)
                * 0.5;
            let mut cba_max: f64 = f64::max(cbasl, cbafl);
            if cba_max > 0.0 {
                cba_max = 1.0 / cba_max;
            }
            let mut cba_fade: f64 = (cbasl * -cba_max + cbafl * cba_max + 1.0) * 0.5;
            if bez_c_thresh > 0.0 {
                input_sample_l *= 1.0
                    - f64::min(
                        (cbasl * (1.0 - cba_fade) + cbafl * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            }
            cba_max = f64::max(cbasr, cbafr);
            if cba_max > 0.0 {
                cba_max = 1.0 / cba_max;
            }
            cba_fade = (cbasr * -cba_max + cbafr * cba_max + 1.0) * 0.5;
            if bez_c_thresh > 0.0 {
                input_sample_r *= 1.0
                    - f64::min(
                        (cbasr * (1.0 - cba_fade) + cbafr * cba_fade) * bez_c_thresh,
                        1.0,
                    );
            }
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let gain: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            input_sample_l *= gain;
            input_sample_r *= gain;
            let mut noise: f64 = 1.0 - f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.076;
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.9085097 * noise + input_sample_l * (1.0 - noise);
                } else {
                    self.last_sample_l = 0.94;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9085097 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.9085097 * noise + self.last_sample_l * (1.0 - noise);
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.9085097 * noise + input_sample_l * (1.0 - noise);
                } else {
                    self.last_sample_l = -0.94;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9085097 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.9085097 * noise + self.last_sample_l * (1.0 - noise);
            }
            self.slew_l[i32::wrapping_mul(spacing, 2) as usize] =
                f64::abs(self.last_sample_l - input_sample_l);
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x > 0 {
                    self.slew_l[(x - 1) as usize] = self.slew_l[x as usize];
                    x -= 1;
                }
            }
            self.intermediate_l[spacing as usize] = input_sample_l;
            input_sample_l = self.last_sample_l;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
            if self.was_pos_clip_l || self.was_neg_clip_l {
                {
                    let mut x: i32 = spacing;
                    while x > 0 {
                        self.last_sample_l += self.intermediate_l[x as usize];
                        x -= 1;
                    }
                }
                self.last_sample_l /= f64::from(spacing);
            }
            let mut final_slew: f64 = 0.0;
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x >= 0 {
                    if final_slew < self.slew_l[x as usize] {
                        final_slew = self.slew_l[x as usize];
                    }
                    x -= 1;
                }
            }
            let mut postclip: f64 = 0.94 / (1.0 + final_slew * 1.3986013);
            if input_sample_l > postclip {
                input_sample_l = postclip;
            }
            if input_sample_l < -postclip {
                input_sample_l = -postclip;
            }
            noise = 1.0 - f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.076;
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.9085097 * noise + input_sample_r * (1.0 - noise);
                } else {
                    self.last_sample_r = 0.94;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9085097 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.9085097 * noise + self.last_sample_r * (1.0 - noise);
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.9085097 * noise + input_sample_r * (1.0 - noise);
                } else {
                    self.last_sample_r = -0.94;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9085097 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.9085097 * noise + self.last_sample_r * (1.0 - noise);
            }
            self.slew_r[i32::wrapping_mul(spacing, 2) as usize] =
                f64::abs(self.last_sample_r - input_sample_r);
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x > 0 {
                    self.slew_r[(x - 1) as usize] = self.slew_r[x as usize];
                    x -= 1;
                }
            }
            self.intermediate_r[spacing as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            if self.was_pos_clip_r || self.was_neg_clip_r {
                {
                    let mut x: i32 = spacing;
                    while x > 0 {
                        self.last_sample_r += self.intermediate_r[x as usize];
                        x -= 1;
                    }
                }
                self.last_sample_r /= f64::from(spacing);
            }
            final_slew = 0.0;
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x >= 0 {
                    if final_slew < self.slew_r[x as usize] {
                        final_slew = self.slew_r[x as usize];
                    }
                    x -= 1;
                }
            }
            postclip = 0.94 / (1.0 + final_slew * 1.3986013);
            if input_sample_r > postclip {
                input_sample_r = postclip;
            }
            if input_sample_r < -postclip {
                input_sample_r = -postclip;
            }
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                * 3.553e-44
                * f64::powf(2.0, f64::from(expon + 62));
            expon = crate::noise::exponent(f64::from(input_sample_r as f32));
            crate::noise::xorshift(&mut self.noise.right);
            crate::noise::decorrelate(self.noise.left, &mut self.noise.right);
            input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                * 3.553e-44
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
