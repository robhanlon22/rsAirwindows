//! Mastering2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["Dark", "TenNines", "TPDFWde", "PaulWde", "NJAD", "Bypass"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mastering2",
    "rsmasu",
    &[
        Parameter::new("Sidepas", 0.0),
        Parameter::new("Glue", 0.0),
        Parameter::new("Scope", 0.5),
        Parameter::new("Skronk", 0.5),
        Parameter::new("Girth", 0.5),
        Parameter::new("Drive", 0.5),
        Parameter::new("Dither", 1.0).menu(MODES),
    ],
)
.with_latency(1);

const PV_AL1: usize = 0;
const PV_SL1: usize = 1;
const ACC_SL1: usize = 2;
const ACC2_SL1: usize = 3;
const PV_AL2: usize = 4;
const PV_SL2: usize = 5;
const ACC_SL2: usize = 6;
const ACC2_SL2: usize = 7;
const PV_AL3: usize = 8;
const PV_SL3: usize = 9;
const ACC_SL3: usize = 10;
const PV_AL4: usize = 11;
const PV_SL4: usize = 12;
const GNDAVG_L: usize = 13;
const OUT_AL: usize = 14;
const GAIN_AL: usize = 15;
const PV_AR1: usize = 16;
const PV_SR1: usize = 17;
const ACC_SR1: usize = 18;
const ACC2_SR1: usize = 19;
const PV_AR2: usize = 20;
const PV_SR2: usize = 21;
const ACC_SR2: usize = 22;
const ACC2_SR2: usize = 23;
const PV_AR3: usize = 24;
const PV_SR3: usize = 25;
const ACC_SR3: usize = 26;
const PV_AR4: usize = 27;
const PV_SR4: usize = 28;
const GNDAVG_R: usize = 29;
const OUT_AR: usize = 30;
const GAIN_AR: usize = 31;
const PREV_SAMP_L1: usize = 0;
const PREV_SLEW_L1: usize = 1;
const ACC_SLEW_L1: usize = 2;
const PREV_SAMP_L2: usize = 3;
const PREV_SLEW_L2: usize = 4;
const ACC_SLEW_L2: usize = 5;
const PREV_SAMP_L3: usize = 6;
const PREV_SLEW_L3: usize = 7;
const ACC_SLEW_L3: usize = 8;
const KAL_GAIN_L: usize = 9;
const KAL_OUT_L: usize = 10;
const KAL_AVG_L: usize = 11;
const PREV_SAMP_R1: usize = 12;
const PREV_SLEW_R1: usize = 13;
const ACC_SLEW_R1: usize = 14;
const PREV_SAMP_R2: usize = 15;
const PREV_SLEW_R2: usize = 16;
const ACC_SLEW_R2: usize = 17;
const PREV_SAMP_R3: usize = 18;
const PREV_SLEW_R3: usize = 19;
const ACC_SLEW_R3: usize = 20;
const KAL_GAIN_R: usize = 21;
const KAL_OUT_R: usize = 22;
const KAL_AVG_R: usize = 23;
#[derive(Debug)]
struct State {
    iir_a: f64,
    iir_b: f64,
    iir_c: f64,
    fp_flip: bool,
    air: [f64; 32],
    kal_m: [f64; 24],
    kal_s: [f64; 24],
    last_sinew_l: f64,
    last_sinew_r: f64,
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    quant_a: i32,
    quant_b: i32,
    expected_slew: f32,
    test_a: f32,
    test_b: f32,
    correction: f64,
    shaped_sample_l: f64,
    shaped_sample_r: f64,
    current_dither: f64,
    dither_l: f64,
    dither_r: f64,
    cutbins_l: bool,
    cutbins_r: bool,
    hotbin_a: i32,
    hotbin_b: i32,
    benfordize: f64,
    total_a: f64,
    total_b: f64,
    output_sample: f64,
    expon: i32,
    ns_odd_l: f64,
    ns_even_l: f64,
    prev_shape_l: f64,
    ns_odd_r: f64,
    ns_even_r: f64,
    prev_shape_r: f64,
    flip: bool,
    dark_sample_l: [f64; 100],
    dark_sample_r: [f64; 100],
    previous_dither_l: f64,
    previous_dither_r: f64,
    byn_l: [f64; 13],
    byn_r: [f64; 13],
    noise_shaping_l: f64,
    noise_shaping_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            iir_a: 0.0,
            iir_b: 0.0,
            iir_c: 0.0,
            fp_flip: true,
            air: [0.0; 32],
            kal_m: [0.0; 24],
            kal_s: [0.0; 24],
            last_sinew_l: 0.0,
            last_sinew_r: 0.0,
            last_sample_l: 0.0,
            intermediate_l: [0.0; 16],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 16],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
            quant_a: 0,
            quant_b: 1,
            expected_slew: 0.0f32,
            test_a: 0.0f32,
            test_b: 0.0f32,
            correction: 0.0,
            shaped_sample_l: 0.0,
            shaped_sample_r: 0.0,
            current_dither: 0.0,
            dither_l: 0.0,
            dither_r: 0.0,
            cutbins_l: false,
            cutbins_r: false,
            hotbin_a: 0,
            hotbin_b: 0,
            benfordize: 0.0,
            total_a: 0.0,
            total_b: 0.0,
            output_sample: 0.0,
            expon: 0,
            ns_odd_l: 0.0,
            ns_even_l: 0.0,
            prev_shape_l: 0.0,
            ns_odd_r: 0.0,
            ns_even_r: 0.0,
            prev_shape_r: 0.0,
            flip: true,
            dark_sample_l: [0.0; 100],
            dark_sample_r: [0.0; 100],
            previous_dither_l: 0.0,
            previous_dither_r: 0.0,
            byn_l: [0.0; 13],
            byn_r: [0.0; 13],
            noise_shaping_l: 0.0,
            noise_shaping_r: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.byn_l[0] = 1000.0;
        state.byn_l[1] = 301.0;
        state.byn_l[2] = 176.0;
        state.byn_l[3] = 125.0;
        state.byn_l[4] = 97.0;
        state.byn_l[5] = 79.0;
        state.byn_l[6] = 67.0;
        state.byn_l[7] = 58.0;
        state.byn_l[8] = 51.0;
        state.byn_l[9] = 46.0;
        state.byn_l[10] = 1000.0;
        state.byn_r[0] = 1000.0;
        state.byn_r[1] = 301.0;
        state.byn_r[2] = 176.0;
        state.byn_r[3] = 125.0;
        state.byn_r[4] = 97.0;
        state.byn_r[5] = 79.0;
        state.byn_r[6] = 67.0;
        state.byn_r[7] = 58.0;
        state.byn_r[8] = 51.0;
        state.byn_r[9] = 46.0;
        state.byn_r[10] = 1000.0;
        state
    }
}

impl Kernel<7> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_sidepas, control_glue, control_scope, control_skronk, control_girth, control_drive, control_dither] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let iir_side = f64::powf(f64::from(control_sidepas), 3.0) * (0.1 / overallscale);
        let thresh_sinew: f64 = (0.25 + (1.0 - f64::from(control_glue)) * 0.333) / overallscale;
        let depth_sinew: f64 = 1.0 - f64::powf(1.0 - f64::from(control_glue), 2.0);
        let treble_zoom = f64::from(control_scope) - 0.5;
        let mut treble_gain: f64 = treble_zoom * f64::abs(treble_zoom) + 1.0;
        if treble_gain > 1.0 {
            treble_gain = f64::powf(treble_gain, 3.0 + f64::sqrt(overallscale));
        }
        let mid_zoom = f64::from(control_skronk) - 0.5;
        let mid_gain: f64 = mid_zoom * f64::abs(mid_zoom) + 1.0;
        let kal_mid: f64 = 0.35 - f64::from(control_skronk) * 0.25;
        let kal_sub: f64 = 0.45 + f64::from(control_skronk) * 0.25;
        let bass_zoom = f64::from(control_girth) * 0.5 - 0.25;
        let bass_gain: f64 = -bass_zoom * f64::abs(bass_zoom) + 1.0;
        let mut sub_gain = f64::from(control_girth) * 0.25 - 0.125 + 1.0;
        if sub_gain < 1.0 {
            sub_gain = 1.0;
        }
        let drive_in = f64::from(control_drive) - 0.5 + 1.0;
        let drive_out: f64 =
            -(f64::from(control_drive) - 0.5) * f64::abs(f64::from(control_drive) - 0.5) + 1.0;
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let dither = MODES.index(control_dither);
        let mut depth: i32 = (17.0 * overallscale) as i32;
        depth = depth.clamp(3, 98);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= drive_in;
            input_sample_r *= drive_in;
            let mid: f64 = input_sample_l + input_sample_r;
            let mut side: f64 = input_sample_l - input_sample_r;
            let mut temp: f64 = side;
            if self.fp_flip {
                self.iir_a = self.iir_a * (1.0 - iir_side) + temp * iir_side;
                temp = self.iir_a;
            } else {
                self.iir_b = self.iir_b * (1.0 - iir_side) + temp * iir_side;
                temp = self.iir_b;
            }
            self.iir_c = self.iir_c * (1.0 - iir_side) + temp * iir_side;
            temp = self.iir_c;
            side -= f64::sin(temp);
            self.fp_flip = !self.fp_flip;
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            self.air[PV_SL4] = self.air[PV_AL4] - self.air[PV_AL3];
            self.air[PV_SL3] = self.air[PV_AL3] - self.air[PV_AL2];
            self.air[PV_SL2] = self.air[PV_AL2] - self.air[PV_AL1];
            self.air[PV_SL1] = self.air[PV_AL1] - input_sample_l;
            self.air[ACC_SL3] = self.air[PV_SL4] - self.air[PV_SL3];
            self.air[ACC_SL2] = self.air[PV_SL3] - self.air[PV_SL2];
            self.air[ACC_SL1] = self.air[PV_SL2] - self.air[PV_SL1];
            self.air[ACC2_SL2] = self.air[ACC_SL3] - self.air[ACC_SL2];
            self.air[ACC2_SL1] = self.air[ACC_SL2] - self.air[ACC_SL1];
            self.air[OUT_AL] = -(self.air[PV_AL1] + self.air[PV_SL3] + self.air[ACC2_SL2]
                - (self.air[ACC2_SL2] + self.air[ACC2_SL1]) * 0.5);
            self.air[GAIN_AL] *= 0.5;
            self.air[GAIN_AL] += f64::abs(dry_sample_l - self.air[OUT_AL]) * 0.5;
            if self.air[GAIN_AL] > 0.3 * f64::sqrt(overallscale) {
                self.air[GAIN_AL] = 0.3 * f64::sqrt(overallscale);
            }
            self.air[PV_AL4] = self.air[PV_AL3];
            self.air[PV_AL3] = self.air[PV_AL2];
            self.air[PV_AL2] = self.air[PV_AL1];
            self.air[PV_AL1] = self.air[GAIN_AL] * self.air[OUT_AL] + dry_sample_l;
            let mut mid_l: f64 = dry_sample_l
                - (self.air[OUT_AL] * 0.5 + dry_sample_l * (0.457 - 0.017 * overallscale));
            temp = (mid_l + self.air[GNDAVG_L]) * 0.5;
            self.air[GNDAVG_L] = mid_l;
            mid_l = temp;
            let mut treble_l: f64 = dry_sample_l - mid_l;
            self.air[PV_SR4] = self.air[PV_AR4] - self.air[PV_AR3];
            self.air[PV_SR3] = self.air[PV_AR3] - self.air[PV_AR2];
            self.air[PV_SR2] = self.air[PV_AR2] - self.air[PV_AR1];
            self.air[PV_SR1] = self.air[PV_AR1] - input_sample_r;
            self.air[ACC_SR3] = self.air[PV_SR4] - self.air[PV_SR3];
            self.air[ACC_SR2] = self.air[PV_SR3] - self.air[PV_SR2];
            self.air[ACC_SR1] = self.air[PV_SR2] - self.air[PV_SR1];
            self.air[ACC2_SR2] = self.air[ACC_SR3] - self.air[ACC_SR2];
            self.air[ACC2_SR1] = self.air[ACC_SR2] - self.air[ACC_SR1];
            self.air[OUT_AR] = -(self.air[PV_AR1] + self.air[PV_SR3] + self.air[ACC2_SR2]
                - (self.air[ACC2_SR2] + self.air[ACC2_SR1]) * 0.5);
            self.air[GAIN_AR] *= 0.5;
            self.air[GAIN_AR] += f64::abs(dry_sample_r - self.air[OUT_AR]) * 0.5;
            if self.air[GAIN_AR] > 0.3 * f64::sqrt(overallscale) {
                self.air[GAIN_AR] = 0.3 * f64::sqrt(overallscale);
            }
            self.air[PV_AR4] = self.air[PV_AR3];
            self.air[PV_AR3] = self.air[PV_AR2];
            self.air[PV_AR2] = self.air[PV_AR1];
            self.air[PV_AR1] = self.air[GAIN_AR] * self.air[OUT_AR] + dry_sample_r;
            let mut mid_r: f64 = dry_sample_r
                - (self.air[OUT_AR] * 0.5 + dry_sample_r * (0.457 - 0.017 * overallscale));
            temp = (mid_r + self.air[GNDAVG_R]) * 0.5;
            self.air[GNDAVG_R] = mid_r;
            mid_r = temp;
            let mut treble_r: f64 = dry_sample_r - mid_r;
            temp = mid_l;
            self.kal_m[PREV_SLEW_L3] += self.kal_m[PREV_SAMP_L3] - self.kal_m[PREV_SAMP_L2];
            self.kal_m[PREV_SLEW_L3] *= 0.5;
            self.kal_m[PREV_SLEW_L2] += self.kal_m[PREV_SAMP_L2] - self.kal_m[PREV_SAMP_L1];
            self.kal_m[PREV_SLEW_L2] *= 0.5;
            self.kal_m[PREV_SLEW_L1] += self.kal_m[PREV_SAMP_L1] - mid_l;
            self.kal_m[PREV_SLEW_L1] *= 0.5;
            self.kal_m[ACC_SLEW_L2] += self.kal_m[PREV_SLEW_L3] - self.kal_m[PREV_SLEW_L2];
            self.kal_m[ACC_SLEW_L2] *= 0.5;
            self.kal_m[ACC_SLEW_L1] += self.kal_m[PREV_SLEW_L2] - self.kal_m[PREV_SLEW_L1];
            self.kal_m[ACC_SLEW_L1] *= 0.5;
            self.kal_m[ACC_SLEW_L3] += self.kal_m[ACC_SLEW_L2] - self.kal_m[ACC_SLEW_L1];
            self.kal_m[ACC_SLEW_L3] *= 0.5;
            self.kal_m[KAL_OUT_L] +=
                self.kal_m[PREV_SAMP_L1] + self.kal_m[PREV_SLEW_L2] + self.kal_m[ACC_SLEW_L3];
            self.kal_m[KAL_OUT_L] *= 0.5;
            self.kal_m[KAL_GAIN_L] += f64::abs(temp - self.kal_m[KAL_OUT_L]) * kal_mid * 8.0;
            self.kal_m[KAL_GAIN_L] *= 0.5;
            if self.kal_m[KAL_GAIN_L] > kal_mid * 0.5 {
                self.kal_m[KAL_GAIN_L] = kal_mid * 0.5;
            }
            self.kal_m[KAL_OUT_L] += temp * (1.0 - (0.68 + kal_mid * 0.157));
            self.kal_m[PREV_SAMP_L3] = self.kal_m[PREV_SAMP_L2];
            self.kal_m[PREV_SAMP_L2] = self.kal_m[PREV_SAMP_L1];
            self.kal_m[PREV_SAMP_L1] = self.kal_m[KAL_GAIN_L] * self.kal_m[KAL_OUT_L]
                + (1.0 - self.kal_m[KAL_GAIN_L]) * temp;
            let mut bass_l: f64 = (self.kal_m[KAL_OUT_L] + self.kal_m[KAL_AVG_L]) * 0.5;
            self.kal_m[KAL_AVG_L] = self.kal_m[KAL_OUT_L];
            mid_l -= bass_l;
            temp = mid_r;
            self.kal_m[PREV_SLEW_R3] += self.kal_m[PREV_SAMP_R3] - self.kal_m[PREV_SAMP_R2];
            self.kal_m[PREV_SLEW_R3] *= 0.5;
            self.kal_m[PREV_SLEW_R2] += self.kal_m[PREV_SAMP_R2] - self.kal_m[PREV_SAMP_R1];
            self.kal_m[PREV_SLEW_R2] *= 0.5;
            self.kal_m[PREV_SLEW_R1] += self.kal_m[PREV_SAMP_R1] - mid_r;
            self.kal_m[PREV_SLEW_R1] *= 0.5;
            self.kal_m[ACC_SLEW_R2] += self.kal_m[PREV_SLEW_R3] - self.kal_m[PREV_SLEW_R2];
            self.kal_m[ACC_SLEW_R2] *= 0.5;
            self.kal_m[ACC_SLEW_R1] += self.kal_m[PREV_SLEW_R2] - self.kal_m[PREV_SLEW_R1];
            self.kal_m[ACC_SLEW_R1] *= 0.5;
            self.kal_m[ACC_SLEW_R3] += self.kal_m[ACC_SLEW_R2] - self.kal_m[ACC_SLEW_R1];
            self.kal_m[ACC_SLEW_R3] *= 0.5;
            self.kal_m[KAL_OUT_R] +=
                self.kal_m[PREV_SAMP_R1] + self.kal_m[PREV_SLEW_R2] + self.kal_m[ACC_SLEW_R3];
            self.kal_m[KAL_OUT_R] *= 0.5;
            self.kal_m[KAL_GAIN_R] += f64::abs(temp - self.kal_m[KAL_OUT_R]) * kal_mid * 8.0;
            self.kal_m[KAL_GAIN_R] *= 0.5;
            if self.kal_m[KAL_GAIN_R] > kal_mid * 0.5 {
                self.kal_m[KAL_GAIN_R] = kal_mid * 0.5;
            }
            self.kal_m[KAL_OUT_R] += temp * (1.0 - (0.68 + kal_mid * 0.157));
            self.kal_m[PREV_SAMP_R3] = self.kal_m[PREV_SAMP_R2];
            self.kal_m[PREV_SAMP_R2] = self.kal_m[PREV_SAMP_R1];
            self.kal_m[PREV_SAMP_R1] = self.kal_m[KAL_GAIN_R] * self.kal_m[KAL_OUT_R]
                + (1.0 - self.kal_m[KAL_GAIN_R]) * temp;
            let mut bass_r: f64 = (self.kal_m[KAL_OUT_R] + self.kal_m[KAL_AVG_R]) * 0.5;
            self.kal_m[KAL_AVG_R] = self.kal_m[KAL_OUT_R];
            mid_r -= bass_r;
            temp = bass_l;
            self.kal_s[PREV_SLEW_L3] += self.kal_s[PREV_SAMP_L3] - self.kal_s[PREV_SAMP_L2];
            self.kal_s[PREV_SLEW_L3] *= 0.5;
            self.kal_s[PREV_SLEW_L2] += self.kal_s[PREV_SAMP_L2] - self.kal_s[PREV_SAMP_L1];
            self.kal_s[PREV_SLEW_L2] *= 0.5;
            self.kal_s[PREV_SLEW_L1] += self.kal_s[PREV_SAMP_L1] - bass_l;
            self.kal_s[PREV_SLEW_L1] *= 0.5;
            self.kal_s[ACC_SLEW_L2] += self.kal_s[PREV_SLEW_L3] - self.kal_s[PREV_SLEW_L2];
            self.kal_s[ACC_SLEW_L2] *= 0.5;
            self.kal_s[ACC_SLEW_L1] += self.kal_s[PREV_SLEW_L2] - self.kal_s[PREV_SLEW_L1];
            self.kal_s[ACC_SLEW_L1] *= 0.5;
            self.kal_s[ACC_SLEW_L3] += self.kal_s[ACC_SLEW_L2] - self.kal_s[ACC_SLEW_L1];
            self.kal_s[ACC_SLEW_L3] *= 0.5;
            self.kal_s[KAL_OUT_L] +=
                self.kal_s[PREV_SAMP_L1] + self.kal_s[PREV_SLEW_L2] + self.kal_s[ACC_SLEW_L3];
            self.kal_s[KAL_OUT_L] *= 0.5;
            self.kal_s[KAL_GAIN_L] += f64::abs(temp - self.kal_s[KAL_OUT_L]) * kal_sub * 8.0;
            self.kal_s[KAL_GAIN_L] *= 0.5;
            if self.kal_s[KAL_GAIN_L] > kal_sub * 0.5 {
                self.kal_s[KAL_GAIN_L] = kal_sub * 0.5;
            }
            self.kal_s[KAL_OUT_L] += temp * (1.0 - (0.68 + kal_sub * 0.157));
            self.kal_s[PREV_SAMP_L3] = self.kal_s[PREV_SAMP_L2];
            self.kal_s[PREV_SAMP_L2] = self.kal_s[PREV_SAMP_L1];
            self.kal_s[PREV_SAMP_L1] = self.kal_s[KAL_GAIN_L] * self.kal_s[KAL_OUT_L]
                + (1.0 - self.kal_s[KAL_GAIN_L]) * temp;
            let sub_l: f64 = (self.kal_s[KAL_OUT_L] + self.kal_s[KAL_AVG_L]) * 0.5;
            self.kal_s[KAL_AVG_L] = self.kal_s[KAL_OUT_L];
            bass_l -= sub_l;
            temp = bass_r;
            self.kal_s[PREV_SLEW_R3] += self.kal_s[PREV_SAMP_R3] - self.kal_s[PREV_SAMP_R2];
            self.kal_s[PREV_SLEW_R3] *= 0.5;
            self.kal_s[PREV_SLEW_R2] += self.kal_s[PREV_SAMP_R2] - self.kal_s[PREV_SAMP_R1];
            self.kal_s[PREV_SLEW_R2] *= 0.5;
            self.kal_s[PREV_SLEW_R1] += self.kal_s[PREV_SAMP_R1] - bass_r;
            self.kal_s[PREV_SLEW_R1] *= 0.5;
            self.kal_s[ACC_SLEW_R2] += self.kal_s[PREV_SLEW_R3] - self.kal_s[PREV_SLEW_R2];
            self.kal_s[ACC_SLEW_R2] *= 0.5;
            self.kal_s[ACC_SLEW_R1] += self.kal_s[PREV_SLEW_R2] - self.kal_s[PREV_SLEW_R1];
            self.kal_s[ACC_SLEW_R1] *= 0.5;
            self.kal_s[ACC_SLEW_R3] += self.kal_s[ACC_SLEW_R2] - self.kal_s[ACC_SLEW_R1];
            self.kal_s[ACC_SLEW_R3] *= 0.5;
            self.kal_s[KAL_OUT_R] +=
                self.kal_s[PREV_SAMP_R1] + self.kal_s[PREV_SLEW_R2] + self.kal_s[ACC_SLEW_R3];
            self.kal_s[KAL_OUT_R] *= 0.5;
            self.kal_s[KAL_GAIN_R] += f64::abs(temp - self.kal_s[KAL_OUT_R]) * kal_sub * 8.0;
            self.kal_s[KAL_GAIN_R] *= 0.5;
            if self.kal_s[KAL_GAIN_R] > kal_sub * 0.5 {
                self.kal_s[KAL_GAIN_R] = kal_sub * 0.5;
            }
            self.kal_s[KAL_OUT_R] += temp * (1.0 - (0.68 + kal_sub * 0.157));
            self.kal_s[PREV_SAMP_R3] = self.kal_s[PREV_SAMP_R2];
            self.kal_s[PREV_SAMP_R2] = self.kal_s[PREV_SAMP_R1];
            self.kal_s[PREV_SAMP_R1] = self.kal_s[KAL_GAIN_R] * self.kal_s[KAL_OUT_R]
                + (1.0 - self.kal_s[KAL_GAIN_R]) * temp;
            let sub_r: f64 = (self.kal_s[KAL_OUT_R] + self.kal_s[KAL_AVG_R]) * 0.5;
            self.kal_s[KAL_AVG_R] = self.kal_s[KAL_OUT_R];
            bass_r -= sub_r;
            input_sample_l = sub_l * sub_gain;
            input_sample_r = sub_r * sub_gain;
            if bass_zoom > 0.0 {
                let mut closer: f64 = bass_l * 1.57079633;
                closer = closer.clamp(-1.57079633, 1.57079633);
                bass_l = bass_l * (1.0 - bass_zoom) + f64::sin(closer) * bass_zoom;
                closer = bass_r * 1.57079633;
                closer = closer.clamp(-1.57079633, 1.57079633);
                bass_r = bass_r * (1.0 - bass_zoom) + f64::sin(closer) * bass_zoom;
            }
            if bass_zoom < 0.0 {
                let mut farther = f64::abs(bass_l) * 1.57079633;
                if farther > 1.57079633 {
                    farther = 1.0;
                } else {
                    farther = 1.0 - f64::cos(farther);
                }
                if bass_l > 0.0 {
                    bass_l = bass_l * (1.0 + bass_zoom) - farther * bass_zoom * 1.57079633;
                }
                if bass_l < 0.0 {
                    bass_l = bass_l * (1.0 + bass_zoom) + farther * bass_zoom * 1.57079633;
                }
                farther = f64::abs(bass_r) * 1.57079633;
                if farther > 1.57079633 {
                    farther = 1.0;
                } else {
                    farther = 1.0 - f64::cos(farther);
                }
                if bass_r > 0.0 {
                    bass_r = bass_r * (1.0 + bass_zoom) - farther * bass_zoom * 1.57079633;
                }
                if bass_r < 0.0 {
                    bass_r = bass_r * (1.0 + bass_zoom) + farther * bass_zoom * 1.57079633;
                }
            }
            input_sample_l += bass_l * bass_gain;
            input_sample_r += bass_r * bass_gain;
            if mid_zoom > 0.0 {
                let mut closer: f64 = mid_l * 1.57079633;
                closer = closer.clamp(-1.57079633, 1.57079633);
                mid_l = mid_l * (1.0 - mid_zoom) + f64::sin(closer) * mid_zoom;
                closer = mid_r * 1.57079633;
                closer = closer.clamp(-1.57079633, 1.57079633);
                mid_r = mid_r * (1.0 - mid_zoom) + f64::sin(closer) * mid_zoom;
            }
            if mid_zoom < 0.0 {
                let mut farther = f64::abs(mid_l) * 1.57079633;
                if farther > 1.57079633 {
                    farther = 1.0;
                } else {
                    farther = 1.0 - f64::cos(farther);
                }
                if mid_l > 0.0 {
                    mid_l = mid_l * (1.0 + mid_zoom) - farther * mid_zoom * 1.57079633;
                }
                if mid_l < 0.0 {
                    mid_l = mid_l * (1.0 + mid_zoom) + farther * mid_zoom * 1.57079633;
                }
                farther = f64::abs(mid_r) * 1.57079633;
                if farther > 1.57079633 {
                    farther = 1.0;
                } else {
                    farther = 1.0 - f64::cos(farther);
                }
                if mid_r > 0.0 {
                    mid_r = mid_r * (1.0 + mid_zoom) - farther * mid_zoom * 1.57079633;
                }
                if mid_r < 0.0 {
                    mid_r = mid_r * (1.0 + mid_zoom) + farther * mid_zoom * 1.57079633;
                }
            }
            input_sample_l += mid_l * mid_gain;
            input_sample_r += mid_r * mid_gain;
            if treble_zoom > 0.0 {
                let mut closer: f64 = treble_l * 1.57079633;
                closer = closer.clamp(-1.57079633, 1.57079633);
                treble_l = treble_l * (1.0 - treble_zoom) + f64::sin(closer) * treble_zoom;
                closer = treble_r * 1.57079633;
                closer = closer.clamp(-1.57079633, 1.57079633);
                treble_r = treble_r * (1.0 - treble_zoom) + f64::sin(closer) * treble_zoom;
            }
            if treble_zoom < 0.0 {
                let mut farther = f64::abs(treble_l) * 1.57079633;
                if farther > 1.57079633 {
                    farther = 1.0;
                } else {
                    farther = 1.0 - f64::cos(farther);
                }
                if treble_l > 0.0 {
                    treble_l = treble_l * (1.0 + treble_zoom) - farther * treble_zoom * 1.57079633;
                }
                if treble_l < 0.0 {
                    treble_l = treble_l * (1.0 + treble_zoom) + farther * treble_zoom * 1.57079633;
                }
                farther = f64::abs(treble_r) * 1.57079633;
                if farther > 1.57079633 {
                    farther = 1.0;
                } else {
                    farther = 1.0 - f64::cos(farther);
                }
                if treble_r > 0.0 {
                    treble_r = treble_r * (1.0 + treble_zoom) - farther * treble_zoom * 1.57079633;
                }
                if treble_r < 0.0 {
                    treble_r = treble_r * (1.0 + treble_zoom) + farther * treble_zoom * 1.57079633;
                }
            }
            input_sample_l += treble_l * treble_gain;
            input_sample_r += treble_r * treble_gain;
            input_sample_l *= drive_out;
            input_sample_r *= drive_out;
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = 0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9549925859 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.7058208 + self.last_sample_l * 0.2609148;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = -0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9549925859 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.7058208 + self.last_sample_l * 0.2609148;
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
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = 0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9549925859 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.7058208 + self.last_sample_r * 0.2609148;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = -0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9549925859 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.7058208 + self.last_sample_r * 0.2609148;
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
            temp = input_sample_l;
            let mut sinew: f64 = thresh_sinew * f64::cos(self.last_sinew_l * self.last_sinew_l);
            if input_sample_l - self.last_sinew_l > sinew {
                temp = self.last_sinew_l + sinew;
            }
            if -(input_sample_l - self.last_sinew_l) > sinew {
                temp = self.last_sinew_l - sinew;
            }
            self.last_sinew_l = temp;
            input_sample_l = input_sample_l * (1.0 - depth_sinew) + self.last_sinew_l * depth_sinew;
            temp = input_sample_r;
            sinew = thresh_sinew * f64::cos(self.last_sinew_r * self.last_sinew_r);
            if input_sample_r - self.last_sinew_r > sinew {
                temp = self.last_sinew_r + sinew;
            }
            if -(input_sample_r - self.last_sinew_r) > sinew {
                temp = self.last_sinew_r - sinew;
            }
            self.last_sinew_r = temp;
            input_sample_r = input_sample_r * (1.0 - depth_sinew) + self.last_sinew_r * depth_sinew;
            match dither {
                1 => {
                    input_sample_l *= 8388608.0;
                    input_sample_r *= 8388608.0;
                    self.quant_a = f64::floor(input_sample_l) as i32;
                    self.quant_b = f64::floor(input_sample_l + 1.0) as i32;
                    self.expected_slew = 0.0f32;
                    {
                        let mut x: i32 = 0;
                        while x < depth {
                            self.expected_slew = (f64::from(self.expected_slew)
                                + (self.dark_sample_l[(x + 1) as usize]
                                    - self.dark_sample_l[x as usize]))
                                as f32;
                            x += 1;
                        }
                    }
                    self.expected_slew /= depth as f32;
                    self.test_a = f64::abs(
                        self.dark_sample_l[0]
                            - f64::from(self.quant_a)
                            - f64::from(self.expected_slew),
                    ) as f32;
                    self.test_b = f64::abs(
                        self.dark_sample_l[0]
                            - f64::from(self.quant_b)
                            - f64::from(self.expected_slew),
                    ) as f32;
                    if self.test_a < self.test_b {
                        input_sample_l = f64::from(self.quant_a);
                    } else {
                        input_sample_l = f64::from(self.quant_b);
                    }
                    {
                        let mut x: i32 = depth;
                        while x >= 0 {
                            self.dark_sample_l[(x + 1) as usize] = self.dark_sample_l[x as usize];
                            x -= 1;
                        }
                    }
                    self.dark_sample_l[0] = input_sample_l;
                    self.quant_a = f64::floor(input_sample_r) as i32;
                    self.quant_b = f64::floor(input_sample_r + 1.0) as i32;
                    self.expected_slew = 0.0f32;
                    {
                        let mut x: i32 = 0;
                        while x < depth {
                            self.expected_slew = (f64::from(self.expected_slew)
                                + (self.dark_sample_r[(x + 1) as usize]
                                    - self.dark_sample_r[x as usize]))
                                as f32;
                            x += 1;
                        }
                    }
                    self.expected_slew /= depth as f32;
                    self.test_a = f64::abs(
                        self.dark_sample_r[0]
                            - f64::from(self.quant_a)
                            - f64::from(self.expected_slew),
                    ) as f32;
                    self.test_b = f64::abs(
                        self.dark_sample_r[0]
                            - f64::from(self.quant_b)
                            - f64::from(self.expected_slew),
                    ) as f32;
                    if self.test_a < self.test_b {
                        input_sample_r = f64::from(self.quant_a);
                    } else {
                        input_sample_r = f64::from(self.quant_b);
                    }
                    {
                        let mut x: i32 = depth;
                        while x >= 0 {
                            self.dark_sample_r[(x + 1) as usize] = self.dark_sample_r[x as usize];
                            x -= 1;
                        }
                    }
                    self.dark_sample_r[0] = input_sample_r;
                    input_sample_l /= 8388608.0;
                    input_sample_r /= 8388608.0;
                }
                2 => {
                    input_sample_l *= 8388608.0;
                    input_sample_r *= 8388608.0;
                    self.correction = 0.0;
                    if self.flip {
                        self.ns_odd_l = self.ns_odd_l * 0.9999999999 + self.prev_shape_l;
                        self.ns_even_l = self.ns_even_l * 0.9999999999 - self.prev_shape_l;
                        self.correction = self.ns_odd_l;
                    } else {
                        self.ns_odd_l = self.ns_odd_l * 0.9999999999 - self.prev_shape_l;
                        self.ns_even_l = self.ns_even_l * 0.9999999999 + self.prev_shape_l;
                        self.correction = self.ns_even_l;
                    }
                    self.shaped_sample_l = input_sample_l + self.correction;
                    self.quant_a = f64::floor(self.shaped_sample_l) as i32;
                    self.quant_b = f64::floor(self.shaped_sample_l + 1.0) as i32;
                    self.expected_slew = 0.0f32;
                    {
                        let mut x: i32 = 0;
                        while x < depth {
                            self.expected_slew = (f64::from(self.expected_slew)
                                + (self.dark_sample_l[(x + 1) as usize]
                                    - self.dark_sample_l[x as usize]))
                                as f32;
                            x += 1;
                        }
                    }
                    self.expected_slew /= depth as f32;
                    self.test_a = f64::abs(
                        self.dark_sample_l[0]
                            - f64::from(self.quant_a)
                            - f64::from(self.expected_slew),
                    ) as f32;
                    self.test_b = f64::abs(
                        self.dark_sample_l[0]
                            - f64::from(self.quant_b)
                            - f64::from(self.expected_slew),
                    ) as f32;
                    if self.test_a < self.test_b {
                        input_sample_l = f64::from(self.quant_a);
                    } else {
                        input_sample_l = f64::from(self.quant_b);
                    }
                    {
                        let mut x: i32 = depth;
                        while x >= 0 {
                            self.dark_sample_l[(x + 1) as usize] = self.dark_sample_l[x as usize];
                            x -= 1;
                        }
                    }
                    self.dark_sample_l[0] = input_sample_l;
                    self.prev_shape_l =
                        (f64::floor(self.shaped_sample_l) - input_sample_l) * 0.9999999999;
                    self.correction = 0.0;
                    if self.flip {
                        self.ns_odd_r = self.ns_odd_r * 0.9999999999 + self.prev_shape_r;
                        self.ns_even_r = self.ns_even_r * 0.9999999999 - self.prev_shape_r;
                        self.correction = self.ns_odd_r;
                    } else {
                        self.ns_odd_r = self.ns_odd_r * 0.9999999999 - self.prev_shape_r;
                        self.ns_even_r = self.ns_even_r * 0.9999999999 + self.prev_shape_r;
                        self.correction = self.ns_even_r;
                    }
                    self.shaped_sample_r = input_sample_r + self.correction;
                    self.quant_a = f64::floor(self.shaped_sample_r) as i32;
                    self.quant_b = f64::floor(self.shaped_sample_r + 1.0) as i32;
                    self.expected_slew = 0.0f32;
                    {
                        let mut x: i32 = 0;
                        while x < depth {
                            self.expected_slew = (f64::from(self.expected_slew)
                                + (self.dark_sample_r[(x + 1) as usize]
                                    - self.dark_sample_r[x as usize]))
                                as f32;
                            x += 1;
                        }
                    }
                    self.expected_slew /= depth as f32;
                    self.test_a = f64::abs(
                        self.dark_sample_r[0]
                            - f64::from(self.quant_a)
                            - f64::from(self.expected_slew),
                    ) as f32;
                    self.test_b = f64::abs(
                        self.dark_sample_r[0]
                            - f64::from(self.quant_b)
                            - f64::from(self.expected_slew),
                    ) as f32;
                    if self.test_a < self.test_b {
                        input_sample_r = f64::from(self.quant_a);
                    } else {
                        input_sample_r = f64::from(self.quant_b);
                    }
                    {
                        let mut x: i32 = depth;
                        while x >= 0 {
                            self.dark_sample_r[(x + 1) as usize] = self.dark_sample_r[x as usize];
                            x -= 1;
                        }
                    }
                    self.dark_sample_r[0] = input_sample_r;
                    self.prev_shape_r =
                        (f64::floor(self.shaped_sample_r) - input_sample_r) * 0.9999999999;
                    self.flip = !self.flip;
                    input_sample_l /= 8388608.0;
                    input_sample_r /= 8388608.0;
                }
                3 => {
                    input_sample_l *= 8388608.0;
                    input_sample_r *= 8388608.0;
                    self.dither_l = -1.0;
                    self.dither_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.left);
                    self.dither_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    self.dither_r = -1.0;
                    self.dither_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    crate::noise::xorshift(&mut self.noise.right);
                    self.dither_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    if f64::abs(self.dither_l - self.dither_r) < 0.5 {
                        self.dither_l = -1.0;
                        self.dither_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                        crate::noise::xorshift(&mut self.noise.left);
                        self.dither_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    }
                    if f64::abs(self.dither_l - self.dither_r) < 0.5 {
                        self.dither_r = -1.0;
                        self.dither_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                        crate::noise::xorshift(&mut self.noise.right);
                        self.dither_r += f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    }
                    if f64::abs(self.dither_l - self.dither_r) < 0.5 {
                        self.dither_l = -1.0;
                        self.dither_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                        crate::noise::xorshift(&mut self.noise.left);
                        self.dither_l += f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    }
                    input_sample_l = f64::floor(input_sample_l + self.dither_l);
                    input_sample_r = f64::floor(input_sample_r + self.dither_r);
                    input_sample_l /= 8388608.0;
                    input_sample_r /= 8388608.0;
                }
                4 => {
                    input_sample_l *= 8388608.0;
                    input_sample_r *= 8388608.0;
                    self.current_dither = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                    self.dither_l = self.current_dither;
                    self.dither_l -= self.previous_dither_l;
                    self.previous_dither_l = self.current_dither;
                    self.current_dither = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                    self.dither_r = self.current_dither;
                    self.dither_r -= self.previous_dither_r;
                    self.previous_dither_r = self.current_dither;
                    if f64::abs(self.dither_l - self.dither_r) < 0.5 {
                        crate::noise::xorshift(&mut self.noise.left);
                        self.current_dither = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                        self.dither_l = self.current_dither;
                        self.dither_l -= self.previous_dither_l;
                        self.previous_dither_l = self.current_dither;
                    }
                    if f64::abs(self.dither_l - self.dither_r) < 0.5 {
                        crate::noise::xorshift(&mut self.noise.right);
                        self.current_dither = f64::from(self.noise.right) / crate::noise::UINT_MAX;
                        self.dither_r = self.current_dither;
                        self.dither_r -= self.previous_dither_r;
                        self.previous_dither_r = self.current_dither;
                    }
                    if f64::abs(self.dither_l - self.dither_r) < 0.5 {
                        crate::noise::xorshift(&mut self.noise.left);
                        self.current_dither = f64::from(self.noise.left) / crate::noise::UINT_MAX;
                        self.dither_l = self.current_dither;
                        self.dither_l -= self.previous_dither_l;
                        self.previous_dither_l = self.current_dither;
                    }
                    input_sample_l = f64::floor(input_sample_l + self.dither_l);
                    input_sample_r = f64::floor(input_sample_r + self.dither_r);
                    input_sample_l /= 8388608.0;
                    input_sample_r /= 8388608.0;
                }
                5 => {
                    input_sample_l *= 8388608.0;
                    input_sample_r *= 8388608.0;
                    self.cutbins_l = false;
                    self.cutbins_r = false;
                    dry_sample_l = input_sample_l;
                    input_sample_l -= self.noise_shaping_l;
                    self.benfordize = f64::floor(input_sample_l);
                    while self.benfordize >= 1.0 {
                        self.benfordize /= 10.0;
                    }
                    while self.benfordize < 1.0 && self.benfordize > 1e-07 {
                        self.benfordize *= 10.0;
                    }
                    self.hotbin_a = f64::floor(self.benfordize) as i32;
                    self.total_a = 0.0;
                    if self.hotbin_a > 0 && self.hotbin_a < 10 {
                        self.byn_l[self.hotbin_a as usize] += 1.0;
                        if self.byn_l[self.hotbin_a as usize] > 982.0 {
                            self.cutbins_l = true;
                        }
                        self.total_a += 301.0 - self.byn_l[1];
                        self.total_a += 176.0 - self.byn_l[2];
                        self.total_a += 125.0 - self.byn_l[3];
                        self.total_a += 97.0 - self.byn_l[4];
                        self.total_a += 79.0 - self.byn_l[5];
                        self.total_a += 67.0 - self.byn_l[6];
                        self.total_a += 58.0 - self.byn_l[7];
                        self.total_a += 51.0 - self.byn_l[8];
                        self.total_a += 46.0 - self.byn_l[9];
                        self.byn_l[self.hotbin_a as usize] -= 1.0;
                    } else {
                        self.hotbin_a = 10;
                    }
                    self.benfordize = f64::ceil(input_sample_l);
                    while self.benfordize >= 1.0 {
                        self.benfordize /= 10.0;
                    }
                    while self.benfordize < 1.0 && self.benfordize > 1e-07 {
                        self.benfordize *= 10.0;
                    }
                    self.hotbin_b = f64::floor(self.benfordize) as i32;
                    self.total_b = 0.0;
                    if self.hotbin_b > 0 && self.hotbin_b < 10 {
                        self.byn_l[self.hotbin_b as usize] += 1.0;
                        if self.byn_l[self.hotbin_b as usize] > 982.0 {
                            self.cutbins_l = true;
                        }
                        self.total_b += 301.0 - self.byn_l[1];
                        self.total_b += 176.0 - self.byn_l[2];
                        self.total_b += 125.0 - self.byn_l[3];
                        self.total_b += 97.0 - self.byn_l[4];
                        self.total_b += 79.0 - self.byn_l[5];
                        self.total_b += 67.0 - self.byn_l[6];
                        self.total_b += 58.0 - self.byn_l[7];
                        self.total_b += 51.0 - self.byn_l[8];
                        self.total_b += 46.0 - self.byn_l[9];
                        self.byn_l[self.hotbin_b as usize] -= 1.0;
                    } else {
                        self.hotbin_b = 10;
                    }
                    if self.total_a < self.total_b {
                        self.byn_l[self.hotbin_a as usize] += 1.0;
                        self.output_sample = f64::floor(input_sample_l);
                    } else {
                        self.byn_l[self.hotbin_b as usize] += 1.0;
                        self.output_sample = f64::floor(input_sample_l + 1.0);
                    }
                    if self.cutbins_l {
                        self.byn_l[1] *= 0.99;
                        self.byn_l[2] *= 0.99;
                        self.byn_l[3] *= 0.99;
                        self.byn_l[4] *= 0.99;
                        self.byn_l[5] *= 0.99;
                        self.byn_l[6] *= 0.99;
                        self.byn_l[7] *= 0.99;
                        self.byn_l[8] *= 0.99;
                        self.byn_l[9] *= 0.99;
                        self.byn_l[10] *= 0.99;
                    }
                    self.noise_shaping_l += self.output_sample - dry_sample_l;
                    if self.noise_shaping_l > f64::abs(input_sample_l) {
                        self.noise_shaping_l = f64::abs(input_sample_l);
                    }
                    if self.noise_shaping_l < -f64::abs(input_sample_l) {
                        self.noise_shaping_l = -f64::abs(input_sample_l);
                    }
                    input_sample_l /= 8388608.0;
                    input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                    dry_sample_r = input_sample_r;
                    input_sample_r -= self.noise_shaping_r;
                    self.benfordize = f64::floor(input_sample_r);
                    while self.benfordize >= 1.0 {
                        self.benfordize /= 10.0;
                    }
                    while self.benfordize < 1.0 && self.benfordize > 1e-07 {
                        self.benfordize *= 10.0;
                    }
                    self.hotbin_a = f64::floor(self.benfordize) as i32;
                    self.total_a = 0.0;
                    if self.hotbin_a > 0 && self.hotbin_a < 10 {
                        self.byn_r[self.hotbin_a as usize] += 1.0;
                        if self.byn_r[self.hotbin_a as usize] > 982.0 {
                            self.cutbins_r = true;
                        }
                        self.total_a += 301.0 - self.byn_r[1];
                        self.total_a += 176.0 - self.byn_r[2];
                        self.total_a += 125.0 - self.byn_r[3];
                        self.total_a += 97.0 - self.byn_r[4];
                        self.total_a += 79.0 - self.byn_r[5];
                        self.total_a += 67.0 - self.byn_r[6];
                        self.total_a += 58.0 - self.byn_r[7];
                        self.total_a += 51.0 - self.byn_r[8];
                        self.total_a += 46.0 - self.byn_r[9];
                        self.byn_r[self.hotbin_a as usize] -= 1.0;
                    } else {
                        self.hotbin_a = 10;
                    }
                    self.benfordize = f64::ceil(input_sample_r);
                    while self.benfordize >= 1.0 {
                        self.benfordize /= 10.0;
                    }
                    while self.benfordize < 1.0 && self.benfordize > 1e-07 {
                        self.benfordize *= 10.0;
                    }
                    self.hotbin_b = f64::floor(self.benfordize) as i32;
                    self.total_b = 0.0;
                    if self.hotbin_b > 0 && self.hotbin_b < 10 {
                        self.byn_r[self.hotbin_b as usize] += 1.0;
                        if self.byn_r[self.hotbin_b as usize] > 982.0 {
                            self.cutbins_r = true;
                        }
                        self.total_b += 301.0 - self.byn_r[1];
                        self.total_b += 176.0 - self.byn_r[2];
                        self.total_b += 125.0 - self.byn_r[3];
                        self.total_b += 97.0 - self.byn_r[4];
                        self.total_b += 79.0 - self.byn_r[5];
                        self.total_b += 67.0 - self.byn_r[6];
                        self.total_b += 58.0 - self.byn_r[7];
                        self.total_b += 51.0 - self.byn_r[8];
                        self.total_b += 46.0 - self.byn_r[9];
                        self.byn_r[self.hotbin_b as usize] -= 1.0;
                    } else {
                        self.hotbin_b = 10;
                    }
                    if self.total_a < self.total_b {
                        self.byn_r[self.hotbin_a as usize] += 1.0;
                        self.output_sample = f64::floor(input_sample_r);
                    } else {
                        self.byn_r[self.hotbin_b as usize] += 1.0;
                        self.output_sample = f64::floor(input_sample_r + 1.0);
                    }
                    if self.cutbins_r {
                        self.byn_r[1] *= 0.99;
                        self.byn_r[2] *= 0.99;
                        self.byn_r[3] *= 0.99;
                        self.byn_r[4] *= 0.99;
                        self.byn_r[5] *= 0.99;
                        self.byn_r[6] *= 0.99;
                        self.byn_r[7] *= 0.99;
                        self.byn_r[8] *= 0.99;
                        self.byn_r[9] *= 0.99;
                        self.byn_r[10] *= 0.99;
                    }
                    self.noise_shaping_r += self.output_sample - dry_sample_r;
                    if self.noise_shaping_r > f64::abs(input_sample_r) {
                        self.noise_shaping_r = f64::abs(input_sample_r);
                    }
                    if self.noise_shaping_r < -f64::abs(input_sample_r) {
                        self.noise_shaping_r = -f64::abs(input_sample_r);
                    }
                    input_sample_r /= 8388608.0;
                    input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                }
                6 => {
                    self.expon = crate::noise::exponent(if precision.is_single() {
                        f64::from(input_sample_l as f32)
                    } else {
                        input_sample_l
                    });
                    crate::noise::xorshift(&mut self.noise.left);
                    input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                        * (if precision.is_single() {
                            5.5e-36
                        } else {
                            1.1e-44
                        })
                        * f64::powf(2.0, f64::from(self.expon + 62));
                    self.expon = crate::noise::exponent(if precision.is_single() {
                        f64::from(input_sample_r as f32)
                    } else {
                        input_sample_r
                    });
                    crate::noise::xorshift(&mut self.noise.right);
                    input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                        * (if precision.is_single() {
                            5.5e-36
                        } else {
                            1.1e-44
                        })
                        * f64::powf(2.0, f64::from(self.expon + 62));
                }
                _ => {}
            }
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
