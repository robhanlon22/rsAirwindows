//! ConsoleHPre · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleHPre",
    "rschpp",
    &[
        Parameter::new("Trim", 0.25).curve(|x| (x * 4.0).trunc()),
        Parameter::new("More", 0.0),
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("CrossFd", 0.0),
        Parameter::new("Tr Freq", 0.5).unit("crush"),
        Parameter::new("Treble", 0.0),
        Parameter::new("TrCrush", 0.5),
        Parameter::new("HM Freq", 0.5),
        Parameter::new("HighMid", 0.0),
        Parameter::new("HMCrush", 0.5),
        Parameter::new("LM Freq", 0.5),
        Parameter::new("LowMid", 0.0),
        Parameter::new("LMCrush", 0.5),
        Parameter::new("Bs Freq", 0.5),
        Parameter::new("Bass", 0.0),
        Parameter::new("BsCrush", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Lowpass", 1.0).unit("fltr"),
        Parameter::new("Hipass", 0.0),
        Parameter::new("Fader", 0.5),
    ],
);

const BIQ_FREQ: usize = 0;
const BIQ_A0: usize = 2;
const BIQ_A1: usize = 3;
const BIQ_A2: usize = 4;
const BIQ_B1: usize = 5;
const BIQ_B2: usize = 6;
const BIQ_S_L1: usize = 7;
const BIQ_S_L2: usize = 8;
const BIQ_S_R1: usize = 9;
const BIQ_S_R2: usize = 10;
const BIQS_FREQ: usize = 0;
const BIQS_RESO: usize = 1;
const BIQS_LEVEL: usize = 2;
const BIQS_TEMP: usize = 3;
const BIQS_BIT: usize = 4;
const BIQS_A0: usize = 5;
const BIQS_B1: usize = 7;
const BIQS_B2: usize = 8;
const BIQS_C0: usize = 9;
const BIQS_D1: usize = 11;
const BIQS_D2: usize = 12;
const BIQS_A_L1: usize = 13;
const BIQS_A_L2: usize = 14;
const BIQS_A_R1: usize = 15;
const BIQS_A_R2: usize = 16;
const BIQS_C_L1: usize = 17;
const BIQS_C_L2: usize = 18;
const BIQS_C_R1: usize = 19;
const BIQS_C_R2: usize = 20;
const BIQS_OUT_L: usize = 21;
const BIQS_OUT_R: usize = 22;
const BEZ_AL: usize = 0;
const BEZ_BL: usize = 1;
const BEZ_CL: usize = 2;
const BEZ_CTRL_L: usize = 3;
const BEZ_AR: usize = 4;
const BEZ_BR: usize = 5;
const BEZ_CR: usize = 6;
const BEZ_CTRL_R: usize = 7;
const BEZ_CYCLE: usize = 8;
const DSC_BUF: i32 = 256;
#[derive(Debug)]
struct State {
    high_fast: [f64; 11],
    low_fast: [f64; 11],
    high_fast_liir: f64,
    high_fast_riir: f64,
    low_fast_liir: f64,
    low_fast_riir: f64,
    high: [f64; 23],
    hmid: [f64; 23],
    lmid: [f64; 23],
    bass: [f64; 23],
    bez_comp: [f64; 9],
    bez_max_l: f64,
    bez_min_l: f64,
    bez_gate_l: f64,
    bez_max_r: f64,
    bez_min_r: f64,
    bez_gate_r: f64,
    iir_h_position_l: [f64; 23],
    iir_h_angle_l: [f64; 23],
    iir_h_position_r: [f64; 23],
    iir_h_angle_r: [f64; 23],
    h_bypass: bool,
    iir_l_position_l: [f64; 15],
    iir_l_angle_l: [f64; 15],
    iir_l_position_r: [f64; 15],
    iir_l_angle_r: [f64; 15],
    l_bypass: bool,
    l_freq_a: f64,
    l_freq_b: f64,
    h_freq_a: f64,
    h_freq_b: f64,
    d_ba_l: Box<[f64]>,
    d_ba_pos_l: f64,
    d_ba_xl: i32,
    d_ba_r: Box<[f64]>,
    d_ba_pos_r: f64,
    d_ba_xr: i32,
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
    in_trim_a: f64,
    in_trim_b: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            high_fast: [0.0; 11],
            low_fast: [0.0; 11],
            high_fast_liir: 0.0,
            high_fast_riir: 0.0,
            low_fast_liir: 0.0,
            low_fast_riir: 0.0,
            high: [0.0; 23],
            hmid: [0.0; 23],
            lmid: [0.0; 23],
            bass: [0.0; 23],
            bez_comp: [0.0; 9],
            bez_max_l: 0.0,
            bez_min_l: 0.0,
            bez_gate_l: 2.0,
            bez_max_r: 0.0,
            bez_min_r: 0.0,
            bez_gate_r: 2.0,
            iir_h_position_l: [0.0; 23],
            iir_h_angle_l: [0.0; 23],
            iir_h_position_r: [0.0; 23],
            iir_h_angle_r: [0.0; 23],
            h_bypass: false,
            iir_l_position_l: [0.0; 15],
            iir_l_angle_l: [0.0; 15],
            iir_l_position_r: [0.0; 15],
            iir_l_angle_r: [0.0; 15],
            l_bypass: false,
            l_freq_a: 1.0,
            l_freq_b: 1.0,
            h_freq_a: 0.0,
            h_freq_b: 0.0,
            d_ba_l: buffer(old.as_deref_mut().map(|s| &mut s.d_ba_l), 0.0, 261),
            d_ba_pos_l: 0.0,
            d_ba_xl: 1,
            d_ba_r: buffer(old.map(|s| &mut s.d_ba_r), 0.0, 261),
            d_ba_pos_r: 0.0,
            d_ba_xr: 1,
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
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            noise: noise::Stereo::default(),
        };
        state.bez_comp[BEZ_CYCLE] = 1.0;
        state.h_bypass = false;
        state.l_bypass = false;
        state
    }
}

impl Kernel<25> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 25],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_trim,
            control_more,
            control_high,
            control_mid,
            control_low,
            control_cross_fd,
            control_tr_freq,
            control_treble,
            control_tr_crush,
            control_hm_freq,
            control_high_mid,
            control_hm_crush,
            control_lm_freq,
            control_low_mid,
            control_lm_crush,
            control_bs_freq,
            control_bass,
            control_bs_crush,
            control_thresh,
            control_attack,
            control_release,
            control_gate,
            control_lowpass,
            control_hipass,
            control_fader,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale * 2.0) as i32;
        spacing = spacing.clamp(2, 32);
        let mut more_tape_hack = f64::from(control_more) * 2.0 + 1.0;
        let tapehack_off: bool = f64::from(control_more) == 0.0;
        match (f64::from(control_trim) * 4.0) as i32 {
            0 => {
                more_tape_hack *= 0.5;
            }
            1 => {}
            2 => {
                more_tape_hack *= 2.0;
            }
            3 => {
                more_tape_hack *= 4.0;
            }
            4 => {
                more_tape_hack *= 8.0;
            }
            _ => {}
        }
        let more_discontinuity: f64 = f64::max(
            f64::powf(f64::from(control_more) * 0.42, 3.0) * overallscale,
            1e-05,
        );
        let mut treble_gain = (f64::from(control_high) - 0.5) * 2.0;
        treble_gain = 1.0 + treble_gain * f64::abs(treble_gain) * f64::abs(treble_gain);
        let mut mid_gain = (f64::from(control_mid) - 0.5) * 2.0;
        mid_gain = 1.0 + mid_gain * f64::abs(mid_gain) * f64::abs(mid_gain);
        let mut bass_gain = (f64::from(control_low) - 0.5) * 2.0;
        bass_gain = 1.0 + bass_gain * f64::abs(bass_gain) * f64::abs(bass_gain);
        let mut high_coef: f64 = 0.0;
        let mut low_coef: f64 = 0.0;
        let mut omega: f64;
        let mut biq_k: f64;
        let mut norm: f64;
        let eq_off: bool = treble_gain == 1.0 && mid_gain == 1.0 && bass_gain == 1.0;
        if !eq_off {
            self.high_fast[BIQ_FREQ] = 4000.0 / sample_rate;
            omega = 2.0 * std::f64::consts::PI * (4000.0 / sample_rate);
            biq_k = 2.0 - f64::cos(omega);
            high_coef = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
            self.low_fast[BIQ_FREQ] = 200.0 / sample_rate;
            omega = 2.0 * std::f64::consts::PI * (200.0 / sample_rate);
            biq_k = 2.0 - f64::cos(omega);
            low_coef = -f64::sqrt(biq_k * biq_k - 1.0) + biq_k;
            biq_k = f64::tan(std::f64::consts::PI * self.high_fast[BIQ_FREQ]);
            norm = 1.0 / (1.0 + biq_k + biq_k * biq_k);
            self.high_fast[BIQ_A0] = biq_k * biq_k * norm;
            self.high_fast[BIQ_A1] = 2.0 * self.high_fast[BIQ_A0];
            self.high_fast[BIQ_A2] = self.high_fast[BIQ_A0];
            self.high_fast[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.high_fast[BIQ_B2] = (1.0 - biq_k + biq_k * biq_k) * norm;
            biq_k = f64::tan(std::f64::consts::PI * self.low_fast[BIQ_FREQ]);
            norm = 1.0 / (1.0 + biq_k + biq_k * biq_k);
            self.low_fast[BIQ_A0] = biq_k * biq_k * norm;
            self.low_fast[BIQ_A1] = 2.0 * self.low_fast[BIQ_A0];
            self.low_fast[BIQ_A2] = self.low_fast[BIQ_A0];
            self.low_fast[BIQ_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.low_fast[BIQ_B2] = (1.0 - biq_k + biq_k * biq_k) * norm;
        }
        let cross_fade = f64::from(control_cross_fd);
        let hipcrush_off: bool = cross_fade == 0.0;
        if !hipcrush_off {
            self.high[BIQS_FREQ] =
                (f64::powf(f64::from(control_tr_freq), 2.0) * 16000.0 + 1000.0) / sample_rate;
            if self.high[BIQS_FREQ] < 0.0001 {
                self.high[BIQS_FREQ] = 0.0001;
            }
            self.high[BIQS_BIT] = f64::from(control_tr_crush) * 2.0 - 1.0;
            self.high[BIQS_LEVEL] =
                (1.0 - f64::powf(1.0 - f64::from(control_treble), 2.0)) * 1.618033988749895;
            self.high[BIQS_RESO] = f64::powf(f64::from(control_treble) + 0.6180339887498949, 2.0);
            biq_k = f64::tan(std::f64::consts::PI * self.high[BIQS_FREQ]);
            norm =
                1.0 / (1.0 + biq_k / (self.high[BIQS_RESO] * 0.6180339887498949) + biq_k * biq_k);
            self.high[BIQS_A0] = biq_k / (self.high[BIQS_RESO] * 0.6180339887498949) * norm;
            self.high[BIQS_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.high[BIQS_B2] =
                (1.0 - biq_k / (self.high[BIQS_RESO] * 0.6180339887498949) + biq_k * biq_k) * norm;
            norm = 1.0 / (1.0 + biq_k / (self.high[BIQS_RESO] * 1.618033988749895) + biq_k * biq_k);
            self.high[BIQS_C0] = biq_k / (self.high[BIQS_RESO] * 1.618033988749895) * norm;
            self.high[BIQS_D1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.high[BIQS_D2] =
                (1.0 - biq_k / (self.high[BIQS_RESO] * 1.618033988749895) + biq_k * biq_k) * norm;
            self.hmid[BIQS_FREQ] =
                (f64::powf(f64::from(control_hm_freq), 3.0) * 7000.0 + 300.0) / sample_rate;
            if self.hmid[BIQS_FREQ] < 0.0001 {
                self.hmid[BIQS_FREQ] = 0.0001;
            }
            self.hmid[BIQS_BIT] = f64::from(control_hm_crush) * 2.0 - 1.0;
            self.hmid[BIQS_LEVEL] =
                (1.0 - f64::powf(1.0 - f64::from(control_high_mid), 2.0)) * 1.618033988749895;
            self.hmid[BIQS_RESO] = f64::powf(f64::from(control_high_mid) + 0.6180339887498949, 2.0);
            biq_k = f64::tan(std::f64::consts::PI * self.hmid[BIQS_FREQ]);
            norm =
                1.0 / (1.0 + biq_k / (self.hmid[BIQS_RESO] * 0.6180339887498949) + biq_k * biq_k);
            self.hmid[BIQS_A0] = biq_k / (self.hmid[BIQS_RESO] * 0.6180339887498949) * norm;
            self.hmid[BIQS_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.hmid[BIQS_B2] =
                (1.0 - biq_k / (self.hmid[BIQS_RESO] * 0.6180339887498949) + biq_k * biq_k) * norm;
            norm = 1.0 / (1.0 + biq_k / (self.hmid[BIQS_RESO] * 1.618033988749895) + biq_k * biq_k);
            self.hmid[BIQS_C0] = biq_k / (self.hmid[BIQS_RESO] * 1.618033988749895) * norm;
            self.hmid[BIQS_D1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.hmid[BIQS_D2] =
                (1.0 - biq_k / (self.hmid[BIQS_RESO] * 1.618033988749895) + biq_k * biq_k) * norm;
            self.lmid[BIQS_FREQ] =
                (f64::powf(f64::from(control_lm_freq), 3.0) * 3000.0 + 40.0) / sample_rate;
            if self.lmid[BIQS_FREQ] < 1e-05 {
                self.lmid[BIQS_FREQ] = 1e-05;
            }
            self.lmid[BIQS_BIT] = f64::from(control_lm_crush) * 2.0 - 1.0;
            self.lmid[BIQS_LEVEL] =
                (1.0 - f64::powf(1.0 - f64::from(control_low_mid), 2.0)) * 1.618033988749895;
            self.lmid[BIQS_RESO] = f64::powf(f64::from(control_low_mid) + 0.6180339887498949, 2.0);
            biq_k = f64::tan(std::f64::consts::PI * self.lmid[BIQS_FREQ]);
            norm =
                1.0 / (1.0 + biq_k / (self.lmid[BIQS_RESO] * 0.6180339887498949) + biq_k * biq_k);
            self.lmid[BIQS_A0] = biq_k / (self.lmid[BIQS_RESO] * 0.6180339887498949) * norm;
            self.lmid[BIQS_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.lmid[BIQS_B2] =
                (1.0 - biq_k / (self.lmid[BIQS_RESO] * 0.6180339887498949) + biq_k * biq_k) * norm;
            norm = 1.0 / (1.0 + biq_k / (self.lmid[BIQS_RESO] * 1.618033988749895) + biq_k * biq_k);
            self.lmid[BIQS_C0] = biq_k / (self.lmid[BIQS_RESO] * 1.618033988749895) * norm;
            self.lmid[BIQS_D1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.lmid[BIQS_D2] =
                (1.0 - biq_k / (self.lmid[BIQS_RESO] * 1.618033988749895) + biq_k * biq_k) * norm;
            self.bass[BIQS_FREQ] =
                (f64::powf(f64::from(control_bs_freq), 4.0) * 1000.0 + 20.0) / sample_rate;
            if self.bass[BIQS_FREQ] < 1e-05 {
                self.bass[BIQS_FREQ] = 1e-05;
            }
            self.bass[BIQS_BIT] = f64::from(control_bs_crush) * 2.0 - 1.0;
            self.bass[BIQS_LEVEL] =
                (1.0 - f64::powf(1.0 - f64::from(control_bass), 2.0)) * 1.618033988749895;
            self.bass[BIQS_RESO] = f64::powf(f64::from(control_bass) + 0.6180339887498949, 2.0);
            biq_k = f64::tan(std::f64::consts::PI * self.bass[BIQS_FREQ]);
            norm =
                1.0 / (1.0 + biq_k / (self.bass[BIQS_RESO] * 0.6180339887498949) + biq_k * biq_k);
            self.bass[BIQS_A0] = biq_k / (self.bass[BIQS_RESO] * 0.6180339887498949) * norm;
            self.bass[BIQS_B1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.bass[BIQS_B2] =
                (1.0 - biq_k / (self.bass[BIQS_RESO] * 0.6180339887498949) + biq_k * biq_k) * norm;
            norm = 1.0 / (1.0 + biq_k / (self.bass[BIQS_RESO] * 1.618033988749895) + biq_k * biq_k);
            self.bass[BIQS_C0] = biq_k / (self.bass[BIQS_RESO] * 1.618033988749895) * norm;
            self.bass[BIQS_D1] = 2.0 * (biq_k * biq_k - 1.0) * norm;
            self.bass[BIQS_D2] =
                (1.0 - biq_k / (self.bass[BIQS_RESO] * 1.618033988749895) + biq_k * biq_k) * norm;
        }
        let bez_thresh = f64::powf(1.0 - f64::from(control_thresh), 4.0) * 8.0;
        let mut bez_rez = f64::powf(1.0 - f64::from(control_attack), 4.0) / overallscale;
        let mut slo_rez = f64::powf(1.0 - f64::from(control_release), 4.0) / overallscale;
        let gate = f64::powf(f64::from(control_gate), 4.0);
        bez_rez = bez_rez.clamp(0.0001, 1.0);
        slo_rez = slo_rez.clamp(0.0001, 1.0);
        self.l_freq_a = self.l_freq_b;
        self.l_freq_b = f64::powf(f64::max(f64::from(control_lowpass), 0.002), overallscale);
        self.h_freq_a = self.h_freq_b;
        self.h_freq_b = f64::powf(f64::from(control_hipass), overallscale + 2.0);
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= more_tape_hack;
            input_sample_r *= more_tape_hack;
            if !tapehack_off {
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
                input_sample_l *= more_discontinuity;
                self.d_ba_l[self.d_ba_xl as usize] = input_sample_l;
                self.d_ba_pos_l *= 0.5;
                self.d_ba_pos_l += f64::abs(input_sample_l * (input_sample_l * 0.25 - 0.5) * 0.5);
                self.d_ba_pos_l = f64::min(self.d_ba_pos_l, 1.0);
                let mut d_bdly: i32 = f64::floor(self.d_ba_pos_l * f64::from(DSC_BUF)) as i32;
                let mut d_bi: f64 = self.d_ba_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
                input_sample_l = self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                input_sample_l +=
                    self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_ba_xl += 1;
                if self.d_ba_xl < 0 || self.d_ba_xl >= DSC_BUF {
                    self.d_ba_xl = 0;
                }
                input_sample_l /= more_discontinuity;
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
                input_sample_r *= more_discontinuity;
                self.d_ba_r[self.d_ba_xr as usize] = input_sample_r;
                self.d_ba_pos_r *= 0.5;
                self.d_ba_pos_r += f64::abs(input_sample_r * (input_sample_r * 0.25 - 0.5) * 0.5);
                self.d_ba_pos_r = f64::min(self.d_ba_pos_r, 1.0);
                d_bdly = f64::floor(self.d_ba_pos_r * f64::from(DSC_BUF)) as i32;
                d_bi = self.d_ba_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
                input_sample_r = self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize]
                    * (1.0 - d_bi);
                d_bdly += 1;
                input_sample_r +=
                    self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
                self.d_ba_xr += 1;
                if self.d_ba_xr < 0 || self.d_ba_xr >= DSC_BUF {
                    self.d_ba_xr = 0;
                }
                input_sample_r /= more_discontinuity;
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
            }
            let mut smooth_eql: f64 = input_sample_l;
            let mut smooth_eqr: f64 = input_sample_r;
            if !eq_off {
                let mut treble_fast_l: f64 = input_sample_l;
                let mut out_sample: f64 =
                    treble_fast_l * self.high_fast[BIQ_A0] + self.high_fast[BIQ_S_L1];
                self.high_fast[BIQ_S_L1] = treble_fast_l * self.high_fast[BIQ_A1]
                    - out_sample * self.high_fast[BIQ_B1]
                    + self.high_fast[BIQ_S_L2];
                self.high_fast[BIQ_S_L2] =
                    treble_fast_l * self.high_fast[BIQ_A2] - out_sample * self.high_fast[BIQ_B2];
                let mut mid_fast_l: f64 = out_sample;
                treble_fast_l -= mid_fast_l;
                out_sample = mid_fast_l * self.low_fast[BIQ_A0] + self.low_fast[BIQ_S_L1];
                self.low_fast[BIQ_S_L1] = mid_fast_l * self.low_fast[BIQ_A1]
                    - out_sample * self.low_fast[BIQ_B1]
                    + self.low_fast[BIQ_S_L2];
                self.low_fast[BIQ_S_L2] =
                    mid_fast_l * self.low_fast[BIQ_A2] - out_sample * self.low_fast[BIQ_B2];
                let mut bass_fast_l: f64 = out_sample;
                mid_fast_l -= bass_fast_l;
                treble_fast_l =
                    bass_fast_l * bass_gain + mid_fast_l * mid_gain + treble_fast_l * treble_gain;
                self.high_fast_liir =
                    self.high_fast_liir * high_coef + treble_fast_l * (1.0 - high_coef);
                mid_fast_l = self.high_fast_liir;
                treble_fast_l -= mid_fast_l;
                self.low_fast_liir = self.low_fast_liir * low_coef + mid_fast_l * (1.0 - low_coef);
                bass_fast_l = self.low_fast_liir;
                mid_fast_l -= bass_fast_l;
                smooth_eql =
                    bass_fast_l * bass_gain + mid_fast_l * mid_gain + treble_fast_l * treble_gain;
                let mut treble_fast_r: f64 = input_sample_r;
                out_sample = treble_fast_r * self.high_fast[BIQ_A0] + self.high_fast[BIQ_S_R1];
                self.high_fast[BIQ_S_R1] = treble_fast_r * self.high_fast[BIQ_A1]
                    - out_sample * self.high_fast[BIQ_B1]
                    + self.high_fast[BIQ_S_R2];
                self.high_fast[BIQ_S_R2] =
                    treble_fast_r * self.high_fast[BIQ_A2] - out_sample * self.high_fast[BIQ_B2];
                let mut mid_fast_r: f64 = out_sample;
                treble_fast_r -= mid_fast_r;
                out_sample = mid_fast_r * self.low_fast[BIQ_A0] + self.low_fast[BIQ_S_R1];
                self.low_fast[BIQ_S_R1] = mid_fast_r * self.low_fast[BIQ_A1]
                    - out_sample * self.low_fast[BIQ_B1]
                    + self.low_fast[BIQ_S_R2];
                self.low_fast[BIQ_S_R2] =
                    mid_fast_r * self.low_fast[BIQ_A2] - out_sample * self.low_fast[BIQ_B2];
                let mut bass_fast_r: f64 = out_sample;
                mid_fast_r -= bass_fast_r;
                treble_fast_r =
                    bass_fast_r * bass_gain + mid_fast_r * mid_gain + treble_fast_r * treble_gain;
                self.high_fast_riir =
                    self.high_fast_riir * high_coef + treble_fast_r * (1.0 - high_coef);
                mid_fast_r = self.high_fast_riir;
                treble_fast_r -= mid_fast_r;
                self.low_fast_riir = self.low_fast_riir * low_coef + mid_fast_r * (1.0 - low_coef);
                bass_fast_r = self.low_fast_riir;
                mid_fast_r -= bass_fast_r;
                smooth_eqr =
                    bass_fast_r * bass_gain + mid_fast_r * mid_gain + treble_fast_r * treble_gain;
            }
            let mut parametric_l: f64 = 0.0;
            let mut parametric_r: f64 = 0.0;
            if !hipcrush_off {
                self.high[BIQS_OUT_L] = input_sample_l * f64::abs(self.high[BIQS_LEVEL]);
                self.high[BIQS_TEMP] =
                    self.high[BIQS_OUT_L] * self.high[BIQS_A0] + self.high[BIQS_A_L1];
                self.high[BIQS_A_L1] =
                    self.high[BIQS_A_L2] - self.high[BIQS_TEMP] * self.high[BIQS_B1];
                self.high[BIQS_A_L2] = self.high[BIQS_OUT_L] * -self.high[BIQS_A0]
                    - self.high[BIQS_TEMP] * self.high[BIQS_B2];
                self.high[BIQS_OUT_L] = self.high[BIQS_TEMP];
                if self.high[BIQS_BIT] != 0.0 {
                    let mut bit_factor: f64 = self.high[BIQS_BIT];
                    let crush_gate: bool = bit_factor < 0.0;
                    bit_factor =
                        f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                    self.high[BIQS_OUT_L] *= bit_factor;
                    self.high[BIQS_OUT_L] = f64::floor(
                        self.high[BIQS_OUT_L] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                    );
                    self.high[BIQS_OUT_L] /= bit_factor;
                }
                self.high[BIQS_TEMP] =
                    self.high[BIQS_OUT_L] * self.high[BIQS_C0] + self.high[BIQS_C_L1];
                self.high[BIQS_C_L1] =
                    self.high[BIQS_C_L2] - self.high[BIQS_TEMP] * self.high[BIQS_D1];
                self.high[BIQS_C_L2] = self.high[BIQS_OUT_L] * -self.high[BIQS_C0]
                    - self.high[BIQS_TEMP] * self.high[BIQS_D2];
                self.high[BIQS_OUT_L] = self.high[BIQS_TEMP];
                self.high[BIQS_OUT_L] *= self.high[BIQS_LEVEL];
                self.hmid[BIQS_OUT_L] = input_sample_l * f64::abs(self.hmid[BIQS_LEVEL]);
                self.hmid[BIQS_TEMP] =
                    self.hmid[BIQS_OUT_L] * self.hmid[BIQS_A0] + self.hmid[BIQS_A_L1];
                self.hmid[BIQS_A_L1] =
                    self.hmid[BIQS_A_L2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B1];
                self.hmid[BIQS_A_L2] = self.hmid[BIQS_OUT_L] * -self.hmid[BIQS_A0]
                    - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B2];
                self.hmid[BIQS_OUT_L] = self.hmid[BIQS_TEMP];
                if self.hmid[BIQS_BIT] != 0.0 {
                    let mut bit_factor: f64 = self.hmid[BIQS_BIT];
                    let crush_gate: bool = bit_factor < 0.0;
                    bit_factor =
                        f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                    self.hmid[BIQS_OUT_L] *= bit_factor;
                    self.hmid[BIQS_OUT_L] = f64::floor(
                        self.hmid[BIQS_OUT_L] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                    );
                    self.hmid[BIQS_OUT_L] /= bit_factor;
                }
                self.hmid[BIQS_TEMP] =
                    self.hmid[BIQS_OUT_L] * self.hmid[BIQS_C0] + self.hmid[BIQS_C_L1];
                self.hmid[BIQS_C_L1] =
                    self.hmid[BIQS_C_L2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D1];
                self.hmid[BIQS_C_L2] = self.hmid[BIQS_OUT_L] * -self.hmid[BIQS_C0]
                    - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D2];
                self.hmid[BIQS_OUT_L] = self.hmid[BIQS_TEMP];
                self.hmid[BIQS_OUT_L] *= self.hmid[BIQS_LEVEL];
                self.lmid[BIQS_OUT_L] = input_sample_l * f64::abs(self.lmid[BIQS_LEVEL]);
                self.lmid[BIQS_TEMP] =
                    self.lmid[BIQS_OUT_L] * self.lmid[BIQS_A0] + self.lmid[BIQS_A_L1];
                self.lmid[BIQS_A_L1] =
                    self.lmid[BIQS_A_L2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B1];
                self.lmid[BIQS_A_L2] = self.lmid[BIQS_OUT_L] * -self.lmid[BIQS_A0]
                    - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B2];
                self.lmid[BIQS_OUT_L] = self.lmid[BIQS_TEMP];
                if self.lmid[BIQS_BIT] != 0.0 {
                    let mut bit_factor: f64 = self.lmid[BIQS_BIT];
                    let crush_gate: bool = bit_factor < 0.0;
                    bit_factor =
                        f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                    self.lmid[BIQS_OUT_L] *= bit_factor;
                    self.lmid[BIQS_OUT_L] = f64::floor(
                        self.lmid[BIQS_OUT_L] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                    );
                    self.lmid[BIQS_OUT_L] /= bit_factor;
                }
                self.lmid[BIQS_TEMP] =
                    self.lmid[BIQS_OUT_L] * self.lmid[BIQS_C0] + self.lmid[BIQS_C_L1];
                self.lmid[BIQS_C_L1] =
                    self.lmid[BIQS_C_L2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D1];
                self.lmid[BIQS_C_L2] = self.lmid[BIQS_OUT_L] * -self.lmid[BIQS_C0]
                    - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D2];
                self.lmid[BIQS_OUT_L] = self.lmid[BIQS_TEMP];
                self.lmid[BIQS_OUT_L] *= self.lmid[BIQS_LEVEL];
                self.bass[BIQS_OUT_L] = input_sample_l * f64::abs(self.bass[BIQS_LEVEL]);
                self.bass[BIQS_TEMP] =
                    self.bass[BIQS_OUT_L] * self.bass[BIQS_A0] + self.bass[BIQS_A_L1];
                self.bass[BIQS_A_L1] =
                    self.bass[BIQS_A_L2] - self.bass[BIQS_TEMP] * self.bass[BIQS_B1];
                self.bass[BIQS_A_L2] = self.bass[BIQS_OUT_L] * -self.bass[BIQS_A0]
                    - self.bass[BIQS_TEMP] * self.bass[BIQS_B2];
                self.bass[BIQS_OUT_L] = self.bass[BIQS_TEMP];
                if self.bass[BIQS_BIT] != 0.0 {
                    let mut bit_factor: f64 = self.bass[BIQS_BIT];
                    let crush_gate: bool = bit_factor < 0.0;
                    bit_factor =
                        f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                    self.bass[BIQS_OUT_L] *= bit_factor;
                    self.bass[BIQS_OUT_L] = f64::floor(
                        self.bass[BIQS_OUT_L] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                    );
                    self.bass[BIQS_OUT_L] /= bit_factor;
                }
                self.bass[BIQS_TEMP] =
                    self.bass[BIQS_OUT_L] * self.bass[BIQS_C0] + self.bass[BIQS_C_L1];
                self.bass[BIQS_C_L1] =
                    self.bass[BIQS_C_L2] - self.bass[BIQS_TEMP] * self.bass[BIQS_D1];
                self.bass[BIQS_C_L2] = self.bass[BIQS_OUT_L] * -self.bass[BIQS_C0]
                    - self.bass[BIQS_TEMP] * self.bass[BIQS_D2];
                self.bass[BIQS_OUT_L] = self.bass[BIQS_TEMP];
                self.bass[BIQS_OUT_L] *= self.bass[BIQS_LEVEL];
                parametric_l = self.high[BIQS_OUT_L]
                    + self.hmid[BIQS_OUT_L]
                    + self.lmid[BIQS_OUT_L]
                    + self.bass[BIQS_OUT_L];
                self.high[BIQS_OUT_R] = input_sample_r * f64::abs(self.high[BIQS_LEVEL]);
                self.high[BIQS_TEMP] =
                    self.high[BIQS_OUT_R] * self.high[BIQS_A0] + self.high[BIQS_A_R1];
                self.high[BIQS_A_R1] =
                    self.high[BIQS_A_R2] - self.high[BIQS_TEMP] * self.high[BIQS_B1];
                self.high[BIQS_A_R2] = self.high[BIQS_OUT_R] * -self.high[BIQS_A0]
                    - self.high[BIQS_TEMP] * self.high[BIQS_B2];
                self.high[BIQS_OUT_R] = self.high[BIQS_TEMP];
                if self.high[BIQS_BIT] != 0.0 {
                    let mut bit_factor: f64 = self.high[BIQS_BIT];
                    let crush_gate: bool = bit_factor < 0.0;
                    bit_factor =
                        f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                    self.high[BIQS_OUT_R] *= bit_factor;
                    self.high[BIQS_OUT_R] = f64::floor(
                        self.high[BIQS_OUT_R] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                    );
                    self.high[BIQS_OUT_R] /= bit_factor;
                }
                self.high[BIQS_TEMP] =
                    self.high[BIQS_OUT_R] * self.high[BIQS_C0] + self.high[BIQS_C_R1];
                self.high[BIQS_C_R1] =
                    self.high[BIQS_C_R2] - self.high[BIQS_TEMP] * self.high[BIQS_D1];
                self.high[BIQS_C_R2] = self.high[BIQS_OUT_R] * -self.high[BIQS_C0]
                    - self.high[BIQS_TEMP] * self.high[BIQS_D2];
                self.high[BIQS_OUT_R] = self.high[BIQS_TEMP];
                self.high[BIQS_OUT_R] *= self.high[BIQS_LEVEL];
                self.hmid[BIQS_OUT_R] = input_sample_r * f64::abs(self.hmid[BIQS_LEVEL]);
                self.hmid[BIQS_TEMP] =
                    self.hmid[BIQS_OUT_R] * self.hmid[BIQS_A0] + self.hmid[BIQS_A_R1];
                self.hmid[BIQS_A_R1] =
                    self.hmid[BIQS_A_R2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B1];
                self.hmid[BIQS_A_R2] = self.hmid[BIQS_OUT_R] * -self.hmid[BIQS_A0]
                    - self.hmid[BIQS_TEMP] * self.hmid[BIQS_B2];
                self.hmid[BIQS_OUT_R] = self.hmid[BIQS_TEMP];
                if self.hmid[BIQS_BIT] != 0.0 {
                    let mut bit_factor: f64 = self.hmid[BIQS_BIT];
                    let crush_gate: bool = bit_factor < 0.0;
                    bit_factor =
                        f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                    self.hmid[BIQS_OUT_R] *= bit_factor;
                    self.hmid[BIQS_OUT_R] = f64::floor(
                        self.hmid[BIQS_OUT_R] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                    );
                    self.hmid[BIQS_OUT_R] /= bit_factor;
                }
                self.hmid[BIQS_TEMP] =
                    self.hmid[BIQS_OUT_R] * self.hmid[BIQS_C0] + self.hmid[BIQS_C_R1];
                self.hmid[BIQS_C_R1] =
                    self.hmid[BIQS_C_R2] - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D1];
                self.hmid[BIQS_C_R2] = self.hmid[BIQS_OUT_R] * -self.hmid[BIQS_C0]
                    - self.hmid[BIQS_TEMP] * self.hmid[BIQS_D2];
                self.hmid[BIQS_OUT_R] = self.hmid[BIQS_TEMP];
                self.hmid[BIQS_OUT_R] *= self.hmid[BIQS_LEVEL];
                self.lmid[BIQS_OUT_R] = input_sample_r * f64::abs(self.lmid[BIQS_LEVEL]);
                self.lmid[BIQS_TEMP] =
                    self.lmid[BIQS_OUT_R] * self.lmid[BIQS_A0] + self.lmid[BIQS_A_R1];
                self.lmid[BIQS_A_R1] =
                    self.lmid[BIQS_A_R2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B1];
                self.lmid[BIQS_A_R2] = self.lmid[BIQS_OUT_R] * -self.lmid[BIQS_A0]
                    - self.lmid[BIQS_TEMP] * self.lmid[BIQS_B2];
                self.lmid[BIQS_OUT_R] = self.lmid[BIQS_TEMP];
                if self.lmid[BIQS_BIT] != 0.0 {
                    let mut bit_factor: f64 = self.lmid[BIQS_BIT];
                    let crush_gate: bool = bit_factor < 0.0;
                    bit_factor =
                        f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                    self.lmid[BIQS_OUT_R] *= bit_factor;
                    self.lmid[BIQS_OUT_R] = f64::floor(
                        self.lmid[BIQS_OUT_R] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                    );
                    self.lmid[BIQS_OUT_R] /= bit_factor;
                }
                self.lmid[BIQS_TEMP] =
                    self.lmid[BIQS_OUT_R] * self.lmid[BIQS_C0] + self.lmid[BIQS_C_R1];
                self.lmid[BIQS_C_R1] =
                    self.lmid[BIQS_C_R2] - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D1];
                self.lmid[BIQS_C_R2] = self.lmid[BIQS_OUT_R] * -self.lmid[BIQS_C0]
                    - self.lmid[BIQS_TEMP] * self.lmid[BIQS_D2];
                self.lmid[BIQS_OUT_R] = self.lmid[BIQS_TEMP];
                self.lmid[BIQS_OUT_R] *= self.lmid[BIQS_LEVEL];
                self.bass[BIQS_OUT_R] = input_sample_r * f64::abs(self.bass[BIQS_LEVEL]);
                self.bass[BIQS_TEMP] =
                    self.bass[BIQS_OUT_R] * self.bass[BIQS_A0] + self.bass[BIQS_A_R1];
                self.bass[BIQS_A_R1] =
                    self.bass[BIQS_A_R2] - self.bass[BIQS_TEMP] * self.bass[BIQS_B1];
                self.bass[BIQS_A_R2] = self.bass[BIQS_OUT_R] * -self.bass[BIQS_A0]
                    - self.bass[BIQS_TEMP] * self.bass[BIQS_B2];
                self.bass[BIQS_OUT_R] = self.bass[BIQS_TEMP];
                if self.bass[BIQS_BIT] != 0.0 {
                    let mut bit_factor: f64 = self.bass[BIQS_BIT];
                    let crush_gate: bool = bit_factor < 0.0;
                    bit_factor =
                        f64::powf(2.0, ((1.0 - f64::abs(bit_factor)) * 16.0).clamp(0.5, 16.0));
                    self.bass[BIQS_OUT_R] *= bit_factor;
                    self.bass[BIQS_OUT_R] = f64::floor(
                        self.bass[BIQS_OUT_R] + (if crush_gate { 0.5 / bit_factor } else { 0.0 }),
                    );
                    self.bass[BIQS_OUT_R] /= bit_factor;
                }
                self.bass[BIQS_TEMP] =
                    self.bass[BIQS_OUT_R] * self.bass[BIQS_C0] + self.bass[BIQS_C_R1];
                self.bass[BIQS_C_R1] =
                    self.bass[BIQS_C_R2] - self.bass[BIQS_TEMP] * self.bass[BIQS_D1];
                self.bass[BIQS_C_R2] = self.bass[BIQS_OUT_R] * -self.bass[BIQS_C0]
                    - self.bass[BIQS_TEMP] * self.bass[BIQS_D2];
                self.bass[BIQS_OUT_R] = self.bass[BIQS_TEMP];
                self.bass[BIQS_OUT_R] *= self.bass[BIQS_LEVEL];
                parametric_r = self.high[BIQS_OUT_R]
                    + self.hmid[BIQS_OUT_R]
                    + self.lmid[BIQS_OUT_R]
                    + self.bass[BIQS_OUT_R];
            }
            if f64::abs(input_sample_l) > gate {
                self.bez_gate_l = overallscale / f64::min(bez_rez, slo_rez);
            } else {
                self.bez_gate_l = f64::max(1e-06, self.bez_gate_l - f64::min(bez_rez, slo_rez));
            }
            if f64::abs(input_sample_r) > gate {
                self.bez_gate_r = overallscale / f64::min(bez_rez, slo_rez);
            } else {
                self.bez_gate_r = f64::max(1e-06, self.bez_gate_r - f64::min(bez_rez, slo_rez));
            }
            if bez_thresh > 0.0 {
                input_sample_l *= bez_thresh + 1.0;
                input_sample_r *= bez_thresh + 1.0;
                smooth_eql *= bez_thresh + 1.0;
                smooth_eqr *= bez_thresh + 1.0;
                parametric_l *= bez_thresh + 1.0;
                parametric_r *= bez_thresh + 1.0;
            }
            self.bez_max_l = f64::max(self.bez_max_l, f64::abs(input_sample_l));
            self.bez_min_l = f64::max(self.bez_min_l - slo_rez, f64::abs(input_sample_l));
            self.bez_max_r = f64::max(self.bez_max_r, f64::abs(input_sample_r));
            self.bez_min_r = f64::max(self.bez_min_r - slo_rez, f64::abs(input_sample_r));
            self.bez_comp[BEZ_CYCLE] += bez_rez;
            self.bez_comp[BEZ_CTRL_L] += self.bez_min_l * bez_rez;
            self.bez_comp[BEZ_CTRL_R] += self.bez_min_r * bez_rez;
            if self.bez_comp[BEZ_CYCLE] > 1.0 {
                if self.bez_gate_l < 1.0 {
                    self.bez_comp[BEZ_CTRL_L] /= self.bez_gate_l;
                }
                if self.bez_gate_r < 1.0 {
                    self.bez_comp[BEZ_CTRL_R] /= self.bez_gate_r;
                }
                self.bez_comp[BEZ_CYCLE] -= 1.0;
                self.bez_comp[BEZ_CL] = self.bez_comp[BEZ_BL];
                self.bez_comp[BEZ_BL] = self.bez_comp[BEZ_AL];
                self.bez_comp[BEZ_AL] = self.bez_comp[BEZ_CTRL_L];
                self.bez_comp[BEZ_CTRL_L] = 0.0;
                self.bez_max_l = 0.0;
                self.bez_comp[BEZ_CR] = self.bez_comp[BEZ_BR];
                self.bez_comp[BEZ_BR] = self.bez_comp[BEZ_AR];
                self.bez_comp[BEZ_AR] = self.bez_comp[BEZ_CTRL_R];
                self.bez_comp[BEZ_CTRL_R] = 0.0;
                self.bez_max_r = 0.0;
            }
            let cbl: f64 = self.bez_comp[BEZ_CL] * (1.0 - self.bez_comp[BEZ_CYCLE])
                + self.bez_comp[BEZ_BL] * self.bez_comp[BEZ_CYCLE];
            let bal: f64 = self.bez_comp[BEZ_BL] * (1.0 - self.bez_comp[BEZ_CYCLE])
                + self.bez_comp[BEZ_AL] * self.bez_comp[BEZ_CYCLE];
            let cbal: f64 = (self.bez_comp[BEZ_BL]
                + cbl * (1.0 - self.bez_comp[BEZ_CYCLE])
                + bal * self.bez_comp[BEZ_CYCLE])
                * 0.5;
            let cbr: f64 = self.bez_comp[BEZ_CR] * (1.0 - self.bez_comp[BEZ_CYCLE])
                + self.bez_comp[BEZ_BR] * self.bez_comp[BEZ_CYCLE];
            let bar: f64 = self.bez_comp[BEZ_BR] * (1.0 - self.bez_comp[BEZ_CYCLE])
                + self.bez_comp[BEZ_AR] * self.bez_comp[BEZ_CYCLE];
            let cbar: f64 = (self.bez_comp[BEZ_BR]
                + cbr * (1.0 - self.bez_comp[BEZ_CYCLE])
                + bar * self.bez_comp[BEZ_CYCLE])
                * 0.5;
            input_sample_l = smooth_eql * (1.0 - cross_fade) + parametric_l * cross_fade;
            input_sample_r = smooth_eqr * (1.0 - cross_fade) + parametric_r * cross_fade;
            if bez_thresh > 0.0 {
                input_sample_l *= 1.0 - f64::min(cbal * bez_thresh, 1.0);
                input_sample_r *= 1.0 - f64::min(cbar * bez_thresh, 1.0);
            }
            let h_freq: f64 = ramp.between(self.h_freq_a, self.h_freq_b);
            if h_freq > 0.0 {
                let mut low_sample_l: f64 = input_sample_l;
                let mut low_sample_r: f64 = input_sample_r;
                for count in 0i32..21 {
                    self.iir_h_angle_l[count as usize] = self.iir_h_angle_l[count as usize]
                        * (1.0 - h_freq)
                        + (low_sample_l - self.iir_h_position_l[count as usize]) * h_freq;
                    low_sample_l = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + low_sample_l * h_freq;
                    self.iir_h_position_l[count as usize] = (self.iir_h_position_l[count as usize]
                        + self.iir_h_angle_l[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + low_sample_l * h_freq;
                    input_sample_l -= low_sample_l * (1.0 / 21.0);
                    self.iir_h_angle_r[count as usize] = self.iir_h_angle_r[count as usize]
                        * (1.0 - h_freq)
                        + (low_sample_r - self.iir_h_position_r[count as usize]) * h_freq;
                    low_sample_r = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + low_sample_r * h_freq;
                    self.iir_h_position_r[count as usize] = (self.iir_h_position_r[count as usize]
                        + self.iir_h_angle_r[count as usize] * h_freq)
                        * (1.0 - h_freq)
                        + low_sample_r * h_freq;
                    input_sample_r -= low_sample_r * (1.0 / 21.0);
                }
                self.h_bypass = false;
            } else if !self.h_bypass {
                self.h_bypass = true;
                for count in 0i32..22 {
                    self.iir_h_position_l[count as usize] = 0.0;
                    self.iir_h_angle_l[count as usize] = 0.0;
                    self.iir_h_position_r[count as usize] = 0.0;
                    self.iir_h_angle_r[count as usize] = 0.0;
                }
            }
            let l_freq: f64 = ramp.between(self.l_freq_a, self.l_freq_b);
            if l_freq < 1.0 {
                for count in 0i32..13 {
                    self.iir_l_angle_l[count as usize] = self.iir_l_angle_l[count as usize]
                        * (1.0 - l_freq)
                        + (input_sample_l - self.iir_l_position_l[count as usize]) * l_freq;
                    input_sample_l = (self.iir_l_position_l[count as usize]
                        + self.iir_l_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + input_sample_l * l_freq;
                    self.iir_l_position_l[count as usize] = (self.iir_l_position_l[count as usize]
                        + self.iir_l_angle_l[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + input_sample_l * l_freq;
                    self.iir_l_angle_r[count as usize] = self.iir_l_angle_r[count as usize]
                        * (1.0 - l_freq)
                        + (input_sample_r - self.iir_l_position_r[count as usize]) * l_freq;
                    input_sample_r = (self.iir_l_position_r[count as usize]
                        + self.iir_l_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + input_sample_r * l_freq;
                    self.iir_l_position_r[count as usize] = (self.iir_l_position_r[count as usize]
                        + self.iir_l_angle_r[count as usize] * l_freq)
                        * (1.0 - l_freq)
                        + input_sample_r * l_freq;
                }
                self.l_bypass = false;
            } else if !self.l_bypass {
                self.l_bypass = true;
                for count in 0i32..14 {
                    self.iir_l_position_l[count as usize] = 0.0;
                    self.iir_l_angle_l[count as usize] = 0.0;
                    self.iir_l_position_r[count as usize] = 0.0;
                    self.iir_l_angle_r[count as usize] = 0.0;
                }
            }
            let mut gain: f64 = ramp.between(self.in_trim_a, self.in_trim_b);
            if gain > 1.0 {
                gain *= gain;
            }
            if gain < 1.0 {
                gain = 1.0 - f64::powf(1.0 - gain, 2.0);
            }
            input_sample_l *= gain;
            input_sample_r *= gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
