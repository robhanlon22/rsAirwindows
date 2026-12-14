//! Cabs · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&[
    "HPStack", "Vintage", "Boutiqe", "Large C", "Small C", "BassAmp",
]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Cabs",
    "rskabz",
    &[
        Parameter::new("CabType", 0.0).menu(MODES),
        Parameter::new("Intense", 0.66),
        Parameter::new("Rm Loud", 0.33),
        Parameter::new("CabSize", 0.66),
        Parameter::new("OffAxis", 0.33),
        Parameter::new("Output", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    ata_last3_sample_l: f64,
    ata_last2_sample_l: f64,
    ata_last1_sample_l: f64,
    ata_half_diff_sample_l: f64,
    ata_al: f64,
    ata_bl: f64,
    ata_cl: f64,
    ata_diff_sample_l: f64,
    ata_prev_diff_sample_l: f64,
    b_l: [f64; 90],
    last_sample_l: f64,
    last_half_sample_l: f64,
    last_post_sample_l: f64,
    last_post_half_sample_l: f64,
    post_post_sample_l: f64,
    d_l: [f64; 21],
    control_l: f64,
    iir_head_bump_al: f64,
    iir_head_bump_bl: f64,
    iir_half_head_bump_al: f64,
    iir_half_head_bump_bl: f64,
    last_ref_l: [f64; 7],
    ata_last3_sample_r: f64,
    ata_last2_sample_r: f64,
    ata_last1_sample_r: f64,
    ata_half_diff_sample_r: f64,
    ata_ar: f64,
    ata_br: f64,
    ata_cr: f64,
    ata_diff_sample_r: f64,
    ata_prev_diff_sample_r: f64,
    b_r: [f64; 90],
    last_sample_r: f64,
    last_half_sample_r: f64,
    last_post_sample_r: f64,
    last_post_half_sample_r: f64,
    post_post_sample_r: f64,
    d_r: [f64; 21],
    control_r: f64,
    iir_head_bump_ar: f64,
    iir_head_bump_br: f64,
    iir_half_head_bump_ar: f64,
    iir_half_head_bump_br: f64,
    last_ref_r: [f64; 7],
    flip: bool,
    gcount: i32,
    cycle: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            ata_last3_sample_l: 0.0,
            ata_last2_sample_l: 0.0,
            ata_last1_sample_l: 0.0,
            ata_half_diff_sample_l: 0.0,
            ata_al: 0.0,
            ata_bl: 0.0,
            ata_cl: 0.0,
            ata_diff_sample_l: 0.0,
            ata_prev_diff_sample_l: 0.0,
            b_l: [0.0; 90],
            last_sample_l: 0.0,
            last_half_sample_l: 0.0,
            last_post_sample_l: 0.0,
            last_post_half_sample_l: 0.0,
            post_post_sample_l: 0.0,
            d_l: [0.0; 21],
            control_l: 0.0,
            iir_head_bump_al: 0.0,
            iir_head_bump_bl: 0.0,
            iir_half_head_bump_al: 0.0,
            iir_half_head_bump_bl: 0.0,
            last_ref_l: [0.0; 7],
            ata_last3_sample_r: 0.0,
            ata_last2_sample_r: 0.0,
            ata_last1_sample_r: 0.0,
            ata_half_diff_sample_r: 0.0,
            ata_ar: 0.0,
            ata_br: 0.0,
            ata_cr: 0.0,
            ata_diff_sample_r: 0.0,
            ata_prev_diff_sample_r: 0.0,
            b_r: [0.0; 90],
            last_sample_r: 0.0,
            last_half_sample_r: 0.0,
            last_post_sample_r: 0.0,
            last_post_half_sample_r: 0.0,
            post_post_sample_r: 0.0,
            d_r: [0.0; 21],
            control_r: 0.0,
            iir_head_bump_ar: 0.0,
            iir_head_bump_br: 0.0,
            iir_half_head_bump_ar: 0.0,
            iir_half_head_bump_br: 0.0,
            last_ref_r: [0.0; 7],
            flip: false,
            gcount: 0,
            cycle: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_cab_type, control_intense, control_rm_loud, control_cab_size, control_off_axis, control_output] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let speaker = MODES.index(control_cab_type) + 1;
        let color_intensity = f64::powf(f64::from(control_intense), 4.0);
        let correctboost: f64 = 1.0 + color_intensity * 4.0;
        let correctdrygain: f64 = 1.0 - color_intensity;
        let threshold = f64::powf(1.0 - f64::from(control_rm_loud), 5.0) + 0.021;
        let rarefaction: f64 = f64::cbrt(threshold);
        let post_threshold = f64::sqrt(rarefaction);
        let post_rarefaction: f64 = f64::cbrt(post_threshold);
        let post_trim = f64::sqrt(post_rarefaction);
        let head_bump_freq: f64 = 0.0298 + (1.0 - f64::from(control_cab_size)) / 8.0;
        let lows_pad: f64 = 0.12 + head_bump_freq * 12.0;
        let dcblock = f64::powf(head_bump_freq, 2.0) / 8.0;
        let heavy = f64::powf(f64::from(control_off_axis), 3.0);
        let output = f64::powf(f64::from(control_output), 2.0);
        let mut dynamicconv: f64 = 5.0;
        dynamicconv *= f64::powf(f64::from(control_intense), 2.0);
        dynamicconv *= f64::powf(f64::from(control_rm_loud), 2.0);
        let offset_a: i32 = 4 + (f64::from(control_cab_size) * 5.0) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.cycle += 1;
            if self.cycle == cycle_end {
                let ata_dry_sample_l: f64 = input_sample_l;
                let mut ata_halfway_sample_l: f64 = (input_sample_l
                    + self.ata_last1_sample_l
                    + (-self.ata_last2_sample_l + self.ata_last3_sample_l) * 0.05)
                    / 2.0;
                let ata_half_dry_sample_l: f64 = ata_halfway_sample_l;
                self.ata_last3_sample_l = self.ata_last2_sample_l;
                self.ata_last2_sample_l = self.ata_last1_sample_l;
                self.ata_last1_sample_l = input_sample_l;
                let ata_dry_sample_r: f64 = input_sample_r;
                let mut ata_halfway_sample_r: f64 = (input_sample_r
                    + self.ata_last1_sample_r
                    + (-self.ata_last2_sample_r + self.ata_last3_sample_r) * 0.05)
                    / 2.0;
                let ata_half_dry_sample_r: f64 = ata_halfway_sample_r;
                self.ata_last3_sample_r = self.ata_last2_sample_r;
                self.ata_last2_sample_r = self.ata_last1_sample_r;
                self.ata_last1_sample_r = input_sample_r;
                let mut clamp: f64 = input_sample_l - self.last_sample_l;
                if clamp > threshold {
                    input_sample_l = self.last_sample_l + threshold;
                }
                if -clamp > rarefaction {
                    input_sample_l = self.last_sample_l - rarefaction;
                }
                self.last_sample_l = input_sample_l;
                clamp = input_sample_r - self.last_sample_r;
                if clamp > threshold {
                    input_sample_r = self.last_sample_r + threshold;
                }
                if -clamp > rarefaction {
                    input_sample_r = self.last_sample_r - rarefaction;
                }
                self.last_sample_r = input_sample_r;
                clamp = ata_halfway_sample_l - self.last_half_sample_l;
                if clamp > threshold {
                    ata_halfway_sample_l = self.last_half_sample_l + threshold;
                }
                if -clamp > rarefaction {
                    ata_halfway_sample_l = self.last_half_sample_l - rarefaction;
                }
                self.last_half_sample_l = ata_halfway_sample_l;
                clamp = ata_halfway_sample_r - self.last_half_sample_r;
                if clamp > threshold {
                    ata_halfway_sample_r = self.last_half_sample_r + threshold;
                }
                if -clamp > rarefaction {
                    ata_halfway_sample_r = self.last_half_sample_r - rarefaction;
                }
                self.last_half_sample_r = ata_halfway_sample_r;
                ata_halfway_sample_l -= input_sample_l;
                ata_halfway_sample_r -= input_sample_r;
                if self.gcount < 0 || self.gcount > 10 {
                    self.gcount = 10;
                }
                self.d_l[(self.gcount + 10) as usize] = {
                    self.d_l[self.gcount as usize] = f64::abs(input_sample_l);
                    self.d_l[self.gcount as usize]
                };
                self.control_l += self.d_l[self.gcount as usize] / f64::from(offset_a);
                self.control_l -= self.d_l[(self.gcount + offset_a) as usize] / f64::from(offset_a);
                self.control_l -= 0.0001;
                self.control_l = self.control_l.clamp(0.0, 13.0);
                self.d_r[(self.gcount + 10) as usize] = {
                    self.d_r[self.gcount as usize] = f64::abs(input_sample_r);
                    self.d_r[self.gcount as usize]
                };
                self.control_r += self.d_r[self.gcount as usize] / f64::from(offset_a);
                self.control_r -= self.d_r[(self.gcount + offset_a) as usize] / f64::from(offset_a);
                self.control_r -= 0.0001;
                self.control_r = self.control_r.clamp(0.0, 13.0);
                self.gcount -= 1;
                let applyconv_l: f64 = self.control_l / f64::from(offset_a) * dynamicconv;
                let applyconv_r: f64 = self.control_r / f64::from(offset_a) * dynamicconv;
                self.b_l[82] = self.b_l[81];
                self.b_l[81] = self.b_l[80];
                self.b_l[80] = self.b_l[79];
                self.b_l[79] = self.b_l[78];
                self.b_l[78] = self.b_l[77];
                self.b_l[77] = self.b_l[76];
                self.b_l[76] = self.b_l[75];
                self.b_l[75] = self.b_l[74];
                self.b_l[74] = self.b_l[73];
                self.b_l[73] = self.b_l[72];
                self.b_l[72] = self.b_l[71];
                self.b_l[71] = self.b_l[70];
                self.b_l[70] = self.b_l[69];
                self.b_l[69] = self.b_l[68];
                self.b_l[68] = self.b_l[67];
                self.b_l[67] = self.b_l[66];
                self.b_l[66] = self.b_l[65];
                self.b_l[65] = self.b_l[64];
                self.b_l[64] = self.b_l[63];
                self.b_l[63] = self.b_l[62];
                self.b_l[62] = self.b_l[61];
                self.b_l[61] = self.b_l[60];
                self.b_l[60] = self.b_l[59];
                self.b_l[59] = self.b_l[58];
                self.b_l[58] = self.b_l[57];
                self.b_l[57] = self.b_l[56];
                self.b_l[56] = self.b_l[55];
                self.b_l[55] = self.b_l[54];
                self.b_l[54] = self.b_l[53];
                self.b_l[53] = self.b_l[52];
                self.b_l[52] = self.b_l[51];
                self.b_l[51] = self.b_l[50];
                self.b_l[50] = self.b_l[49];
                self.b_l[49] = self.b_l[48];
                self.b_l[48] = self.b_l[47];
                self.b_l[47] = self.b_l[46];
                self.b_l[46] = self.b_l[45];
                self.b_l[45] = self.b_l[44];
                self.b_l[44] = self.b_l[43];
                self.b_l[43] = self.b_l[42];
                self.b_l[42] = self.b_l[41];
                self.b_l[41] = self.b_l[40];
                self.b_l[40] = self.b_l[39];
                self.b_l[39] = self.b_l[38];
                self.b_l[38] = self.b_l[37];
                self.b_l[37] = self.b_l[36];
                self.b_l[36] = self.b_l[35];
                self.b_l[35] = self.b_l[34];
                self.b_l[34] = self.b_l[33];
                self.b_l[33] = self.b_l[32];
                self.b_l[32] = self.b_l[31];
                self.b_l[31] = self.b_l[30];
                self.b_l[30] = self.b_l[29];
                self.b_l[29] = self.b_l[28];
                self.b_l[28] = self.b_l[27];
                self.b_l[27] = self.b_l[26];
                self.b_l[26] = self.b_l[25];
                self.b_l[25] = self.b_l[24];
                self.b_l[24] = self.b_l[23];
                self.b_l[23] = self.b_l[22];
                self.b_l[22] = self.b_l[21];
                self.b_l[21] = self.b_l[20];
                self.b_l[20] = self.b_l[19];
                self.b_l[19] = self.b_l[18];
                self.b_l[18] = self.b_l[17];
                self.b_l[17] = self.b_l[16];
                self.b_l[16] = self.b_l[15];
                self.b_l[15] = self.b_l[14];
                self.b_l[14] = self.b_l[13];
                self.b_l[13] = self.b_l[12];
                self.b_l[12] = self.b_l[11];
                self.b_l[11] = self.b_l[10];
                self.b_l[10] = self.b_l[9];
                self.b_l[9] = self.b_l[8];
                self.b_l[8] = self.b_l[7];
                self.b_l[7] = self.b_l[6];
                self.b_l[6] = self.b_l[5];
                self.b_l[5] = self.b_l[4];
                self.b_l[4] = self.b_l[3];
                self.b_l[3] = self.b_l[2];
                self.b_l[2] = self.b_l[1];
                self.b_l[1] = self.b_l[0];
                self.b_l[0] = input_sample_l;
                self.b_r[82] = self.b_r[81];
                self.b_r[81] = self.b_r[80];
                self.b_r[80] = self.b_r[79];
                self.b_r[79] = self.b_r[78];
                self.b_r[78] = self.b_r[77];
                self.b_r[77] = self.b_r[76];
                self.b_r[76] = self.b_r[75];
                self.b_r[75] = self.b_r[74];
                self.b_r[74] = self.b_r[73];
                self.b_r[73] = self.b_r[72];
                self.b_r[72] = self.b_r[71];
                self.b_r[71] = self.b_r[70];
                self.b_r[70] = self.b_r[69];
                self.b_r[69] = self.b_r[68];
                self.b_r[68] = self.b_r[67];
                self.b_r[67] = self.b_r[66];
                self.b_r[66] = self.b_r[65];
                self.b_r[65] = self.b_r[64];
                self.b_r[64] = self.b_r[63];
                self.b_r[63] = self.b_r[62];
                self.b_r[62] = self.b_r[61];
                self.b_r[61] = self.b_r[60];
                self.b_r[60] = self.b_r[59];
                self.b_r[59] = self.b_r[58];
                self.b_r[58] = self.b_r[57];
                self.b_r[57] = self.b_r[56];
                self.b_r[56] = self.b_r[55];
                self.b_r[55] = self.b_r[54];
                self.b_r[54] = self.b_r[53];
                self.b_r[53] = self.b_r[52];
                self.b_r[52] = self.b_r[51];
                self.b_r[51] = self.b_r[50];
                self.b_r[50] = self.b_r[49];
                self.b_r[49] = self.b_r[48];
                self.b_r[48] = self.b_r[47];
                self.b_r[47] = self.b_r[46];
                self.b_r[46] = self.b_r[45];
                self.b_r[45] = self.b_r[44];
                self.b_r[44] = self.b_r[43];
                self.b_r[43] = self.b_r[42];
                self.b_r[42] = self.b_r[41];
                self.b_r[41] = self.b_r[40];
                self.b_r[40] = self.b_r[39];
                self.b_r[39] = self.b_r[38];
                self.b_r[38] = self.b_r[37];
                self.b_r[37] = self.b_r[36];
                self.b_r[36] = self.b_r[35];
                self.b_r[35] = self.b_r[34];
                self.b_r[34] = self.b_r[33];
                self.b_r[33] = self.b_r[32];
                self.b_r[32] = self.b_r[31];
                self.b_r[31] = self.b_r[30];
                self.b_r[30] = self.b_r[29];
                self.b_r[29] = self.b_r[28];
                self.b_r[28] = self.b_r[27];
                self.b_r[27] = self.b_r[26];
                self.b_r[26] = self.b_r[25];
                self.b_r[25] = self.b_r[24];
                self.b_r[24] = self.b_r[23];
                self.b_r[23] = self.b_r[22];
                self.b_r[22] = self.b_r[21];
                self.b_r[21] = self.b_r[20];
                self.b_r[20] = self.b_r[19];
                self.b_r[19] = self.b_r[18];
                self.b_r[18] = self.b_r[17];
                self.b_r[17] = self.b_r[16];
                self.b_r[16] = self.b_r[15];
                self.b_r[15] = self.b_r[14];
                self.b_r[14] = self.b_r[13];
                self.b_r[13] = self.b_r[12];
                self.b_r[12] = self.b_r[11];
                self.b_r[11] = self.b_r[10];
                self.b_r[10] = self.b_r[9];
                self.b_r[9] = self.b_r[8];
                self.b_r[8] = self.b_r[7];
                self.b_r[7] = self.b_r[6];
                self.b_r[6] = self.b_r[5];
                self.b_r[5] = self.b_r[4];
                self.b_r[4] = self.b_r[3];
                self.b_r[3] = self.b_r[2];
                self.b_r[2] = self.b_r[1];
                self.b_r[1] = self.b_r[0];
                self.b_r[0] = input_sample_r;
                let mut temp_sample_l: f64 = 0.0;
                let mut temp_sample_r: f64 = 0.0;
                match speaker {
                    1 => {
                        temp_sample_l +=
                            self.b_l[1] * (1.2955048161047513 + 0.19713872057074355 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[2] * (1.4230256989546262 + 0.30599505521284787 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[3] * (1.2872819580419756 + 0.23168333460446133 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[4] * (0.8855378429082269 + 0.14263256172918892 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[5] * (0.3712905491843232 + 0.0015004094420592 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[6] * (0.1215095941255632 + 0.3277627362056911 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[7] * (0.44900065463203775 + 0.7410121492529882 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[8] * (0.5405878190818648 + 1.0782170745900839 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[9] * (0.4936196640179139 + 1.235401090148505 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[10] * (0.39819495093078133 + 1.1124721373091775 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[11] * (0.3137927998543552 + 0.803303603596383 * applyconv_l);
                        temp_sample_l -= self.b_l[12]
                            * (0.30744359242808555 + 0.42132528876858205 * applyconv_l);
                        temp_sample_l -= self.b_l[13]
                            * (0.33943170284673974 + 0.09183418349389982 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[14] * (0.3383877511928639 - 0.06453051658561271 * applyconv_l);
                        temp_sample_l -= self.b_l[15]
                            * (0.30682305697961665 - 0.09549380253249232 * applyconv_l);
                        temp_sample_l -= self.b_l[16]
                            * (0.23408741339295336 - 0.08083404732361277 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[17] * (0.10411746814025019 + 0.0025365128124578 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[18] * (0.00133623776084696 - 0.0444726787086582 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[19] * (0.02461903992114161 + 0.0753067173265555 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[20] * (0.02086715842475373 + 0.227958602368049 * applyconv_l);
                        temp_sample_l += self.b_l[21]
                            * (0.02761433637100917 + 0.26108320417844094 * applyconv_l);
                        temp_sample_l += self.b_l[22]
                            * (0.04475285369162533 + 0.19160705011061663 * applyconv_l);
                        temp_sample_l += self.b_l[23]
                            * (0.09447338372862381 + 0.03681550508743799 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[24] * (0.1344589034372228 - 0.13713036462146147 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[25] * (0.1387286894508812 - 0.2240124237329819 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[26] * (0.1491565009743455 - 0.2671880498152637 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[27] * (0.12766643217091783 - 0.2774566479566043 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[28] * (0.03675849788393101 - 0.1833827817355068 * applyconv_l);
                        temp_sample_l -= self.b_l[29]
                            * (0.06307306864232835 + 0.06089480869040766 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[30] * (0.14947389348962944 + 0.0464210305479848 * applyconv_l);
                        temp_sample_l -= self.b_l[31]
                            * (0.25235266566401526 + 0.08423062596460507 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[32] * (0.3349634404867968 + 0.09808328256677995 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[33] * (0.36590030482175445 + 0.1062265088895818 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[34] * (0.3501519701146437 + 0.08982043516016047 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[35] * (0.2680843758566509 + 0.00735561860229533 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[36] * (0.1162431854329122 - 0.07142484314510467 * applyconv_l);
                        temp_sample_l += self.b_l[37]
                            * (0.05617084165377551 + 0.11785854050350089 * applyconv_l);
                        temp_sample_l += self.b_l[38]
                            * (0.20540028692589385 + 0.20479174663329586 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[39] * (0.3045541500304382 + 0.2907486458009685 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[40] * (0.33810750937829476 + 0.291823079213168 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[41] * (0.3193613336527743 + 0.26535537727394987 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[42] * (0.27388548321981876 + 0.1973504999053835 * applyconv_l);
                        temp_sample_l += self.b_l[43]
                            * (0.21454597517994098 + 0.06415909270247236 * applyconv_l);
                        temp_sample_l += self.b_l[44]
                            * (0.15001045817707717 - 0.03831118543404573 * applyconv_l);
                        temp_sample_l += self.b_l[45]
                            * (0.07283437284653138 - 0.09281952429543777 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[46] * (0.03917872184241358 + 0.1430629146139881 * applyconv_l);
                        temp_sample_l -= self.b_l[47]
                            * (0.16695932032148642 + 0.19138995946950504 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[48] * (0.2705585446690946 + 0.22531296466343192 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[49] * (0.3325635730757827 + 0.23305840475692102 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[50] * (0.3345977011683444 + 0.2409182261891757 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[51] * (0.2715668723633809 + 0.24062938573512443 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[52] * (0.17197093288412094 + 0.1908308509199342 * applyconv_l);
                        temp_sample_l -= self.b_l[53]
                            * (0.06738628195910543 + 0.10268609751019808 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[54] * (0.0022242921820429 + 0.01439664435720548 * applyconv_l);
                        temp_sample_l += self.b_l[55]
                            * (0.01346992803494091 + 0.15947137113534526 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[56] * (0.02038911881377448 - 0.2676317075241616 * applyconv_l);
                        temp_sample_l -= self.b_l[57]
                            * (0.08233579178189687 - 0.29415931086406055 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[58] * (0.15447855089824883 - 0.2648918699084081 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[59] * (0.20518281113362655 - 0.1613538225752286 * applyconv_l);
                        temp_sample_l -= self.b_l[60]
                            * (0.22244686050232007 + 0.00847180390247432 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[61] * (0.21849243134998034 + 0.1446059524575374 * applyconv_l);
                        temp_sample_l -= self.b_l[62]
                            * (0.20256105734574054 + 0.18932793221831667 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[63] * (0.186040700542954 + 0.17250665610927965 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[64] * (0.1722284432205823 + 0.12992472027850357 * applyconv_l);
                        temp_sample_l -= self.b_l[65]
                            * (0.14447856616566443 + 0.09089219002147308 * applyconv_l);
                        temp_sample_l -= self.b_l[66]
                            * (0.10385520794251019 + 0.08600465834570559 * applyconv_l);
                        temp_sample_l -= self.b_l[67]
                            * (0.07124435678265063 + 0.09071532210549428 * applyconv_l);
                        temp_sample_l -= self.b_l[68]
                            * (0.05216857461197572 + 0.06794061706070262 * applyconv_l);
                        temp_sample_l -= self.b_l[69]
                            * (0.05235381920184123 + 0.02818101717909346 * applyconv_l);
                        temp_sample_l -= self.b_l[70]
                            * (0.07569701245553526 - 0.00634228544764946 * applyconv_l);
                        temp_sample_l -= self.b_l[71]
                            * (0.10320125382718826 - 0.02751486906644141 * applyconv_l);
                        temp_sample_l -= self.b_l[72]
                            * (0.12122120969079088 - 0.05434007312178933 * applyconv_l);
                        temp_sample_l -= self.b_l[73]
                            * (0.13438969117200902 - 0.09135218559713874 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[74] * (0.1353439043752998 - 0.10437672041458675 * applyconv_l);
                        temp_sample_l -= self.b_l[75]
                            * (0.11424128854188388 - 0.08693450726462598 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[76] * (0.08166894518596159 - 0.0694998943147512 * applyconv_l);
                        temp_sample_l -= self.b_l[77]
                            * (0.04293976378555305 - 0.05718625137421843 * applyconv_l);
                        temp_sample_l += self.b_l[78]
                            * (0.00933076320644409 + 0.01728285211520138 * applyconv_l);
                        temp_sample_l += self.b_l[79]
                            * (0.06450430362918153 - 0.02492994833691022 * applyconv_l);
                        temp_sample_l += self.b_l[80]
                            * (0.10187400687649277 - 0.03578455940532403 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[81] * (0.1103976329409457 - 0.03995523517573508 * applyconv_l);
                        temp_sample_l += self.b_l[82]
                            * (0.08557960776024547 - 0.03482514309492527 * applyconv_l);
                        temp_sample_l += self.b_l[83]
                            * (0.02730881850805332 - 0.00514750108411127 * applyconv_l);
                        temp_sample_r +=
                            self.b_r[1] * (1.2955048161047513 + 0.19713872057074355 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[2] * (1.4230256989546262 + 0.30599505521284787 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[3] * (1.2872819580419756 + 0.23168333460446133 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[4] * (0.8855378429082269 + 0.14263256172918892 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[5] * (0.3712905491843232 + 0.0015004094420592 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[6] * (0.1215095941255632 + 0.3277627362056911 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[7] * (0.44900065463203775 + 0.7410121492529882 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[8] * (0.5405878190818648 + 1.0782170745900839 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[9] * (0.4936196640179139 + 1.235401090148505 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[10] * (0.39819495093078133 + 1.1124721373091775 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[11] * (0.3137927998543552 + 0.803303603596383 * applyconv_r);
                        temp_sample_r -= self.b_r[12]
                            * (0.30744359242808555 + 0.42132528876858205 * applyconv_r);
                        temp_sample_r -= self.b_r[13]
                            * (0.33943170284673974 + 0.09183418349389982 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[14] * (0.3383877511928639 - 0.06453051658561271 * applyconv_r);
                        temp_sample_r -= self.b_r[15]
                            * (0.30682305697961665 - 0.09549380253249232 * applyconv_r);
                        temp_sample_r -= self.b_r[16]
                            * (0.23408741339295336 - 0.08083404732361277 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[17] * (0.10411746814025019 + 0.0025365128124578 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[18] * (0.00133623776084696 - 0.0444726787086582 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[19] * (0.02461903992114161 + 0.0753067173265555 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[20] * (0.02086715842475373 + 0.227958602368049 * applyconv_r);
                        temp_sample_r += self.b_r[21]
                            * (0.02761433637100917 + 0.26108320417844094 * applyconv_r);
                        temp_sample_r += self.b_r[22]
                            * (0.04475285369162533 + 0.19160705011061663 * applyconv_r);
                        temp_sample_r += self.b_r[23]
                            * (0.09447338372862381 + 0.03681550508743799 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[24] * (0.1344589034372228 - 0.13713036462146147 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[25] * (0.1387286894508812 - 0.2240124237329819 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[26] * (0.1491565009743455 - 0.2671880498152637 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[27] * (0.12766643217091783 - 0.2774566479566043 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[28] * (0.03675849788393101 - 0.1833827817355068 * applyconv_r);
                        temp_sample_r -= self.b_r[29]
                            * (0.06307306864232835 + 0.06089480869040766 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[30] * (0.14947389348962944 + 0.0464210305479848 * applyconv_r);
                        temp_sample_r -= self.b_r[31]
                            * (0.25235266566401526 + 0.08423062596460507 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[32] * (0.3349634404867968 + 0.09808328256677995 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[33] * (0.36590030482175445 + 0.1062265088895818 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[34] * (0.3501519701146437 + 0.08982043516016047 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[35] * (0.2680843758566509 + 0.00735561860229533 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[36] * (0.1162431854329122 - 0.07142484314510467 * applyconv_r);
                        temp_sample_r += self.b_r[37]
                            * (0.05617084165377551 + 0.11785854050350089 * applyconv_r);
                        temp_sample_r += self.b_r[38]
                            * (0.20540028692589385 + 0.20479174663329586 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[39] * (0.3045541500304382 + 0.2907486458009685 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[40] * (0.33810750937829476 + 0.291823079213168 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[41] * (0.3193613336527743 + 0.26535537727394987 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[42] * (0.27388548321981876 + 0.1973504999053835 * applyconv_r);
                        temp_sample_r += self.b_r[43]
                            * (0.21454597517994098 + 0.06415909270247236 * applyconv_r);
                        temp_sample_r += self.b_r[44]
                            * (0.15001045817707717 - 0.03831118543404573 * applyconv_r);
                        temp_sample_r += self.b_r[45]
                            * (0.07283437284653138 - 0.09281952429543777 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[46] * (0.03917872184241358 + 0.1430629146139881 * applyconv_r);
                        temp_sample_r -= self.b_r[47]
                            * (0.16695932032148642 + 0.19138995946950504 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[48] * (0.2705585446690946 + 0.22531296466343192 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[49] * (0.3325635730757827 + 0.23305840475692102 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[50] * (0.3345977011683444 + 0.2409182261891757 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[51] * (0.2715668723633809 + 0.24062938573512443 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[52] * (0.17197093288412094 + 0.1908308509199342 * applyconv_r);
                        temp_sample_r -= self.b_r[53]
                            * (0.06738628195910543 + 0.10268609751019808 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[54] * (0.0022242921820429 + 0.01439664435720548 * applyconv_r);
                        temp_sample_r += self.b_r[55]
                            * (0.01346992803494091 + 0.15947137113534526 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[56] * (0.02038911881377448 - 0.2676317075241616 * applyconv_r);
                        temp_sample_r -= self.b_r[57]
                            * (0.08233579178189687 - 0.29415931086406055 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[58] * (0.15447855089824883 - 0.2648918699084081 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[59] * (0.20518281113362655 - 0.1613538225752286 * applyconv_r);
                        temp_sample_r -= self.b_r[60]
                            * (0.22244686050232007 + 0.00847180390247432 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[61] * (0.21849243134998034 + 0.1446059524575374 * applyconv_r);
                        temp_sample_r -= self.b_r[62]
                            * (0.20256105734574054 + 0.18932793221831667 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[63] * (0.186040700542954 + 0.17250665610927965 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[64] * (0.1722284432205823 + 0.12992472027850357 * applyconv_r);
                        temp_sample_r -= self.b_r[65]
                            * (0.14447856616566443 + 0.09089219002147308 * applyconv_r);
                        temp_sample_r -= self.b_r[66]
                            * (0.10385520794251019 + 0.08600465834570559 * applyconv_r);
                        temp_sample_r -= self.b_r[67]
                            * (0.07124435678265063 + 0.09071532210549428 * applyconv_r);
                        temp_sample_r -= self.b_r[68]
                            * (0.05216857461197572 + 0.06794061706070262 * applyconv_r);
                        temp_sample_r -= self.b_r[69]
                            * (0.05235381920184123 + 0.02818101717909346 * applyconv_r);
                        temp_sample_r -= self.b_r[70]
                            * (0.07569701245553526 - 0.00634228544764946 * applyconv_r);
                        temp_sample_r -= self.b_r[71]
                            * (0.10320125382718826 - 0.02751486906644141 * applyconv_r);
                        temp_sample_r -= self.b_r[72]
                            * (0.12122120969079088 - 0.05434007312178933 * applyconv_r);
                        temp_sample_r -= self.b_r[73]
                            * (0.13438969117200902 - 0.09135218559713874 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[74] * (0.1353439043752998 - 0.10437672041458675 * applyconv_r);
                        temp_sample_r -= self.b_r[75]
                            * (0.11424128854188388 - 0.08693450726462598 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[76] * (0.08166894518596159 - 0.0694998943147512 * applyconv_r);
                        temp_sample_r -= self.b_r[77]
                            * (0.04293976378555305 - 0.05718625137421843 * applyconv_r);
                        temp_sample_r += self.b_r[78]
                            * (0.00933076320644409 + 0.01728285211520138 * applyconv_r);
                        temp_sample_r += self.b_r[79]
                            * (0.06450430362918153 - 0.02492994833691022 * applyconv_r);
                        temp_sample_r += self.b_r[80]
                            * (0.10187400687649277 - 0.03578455940532403 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[81] * (0.1103976329409457 - 0.03995523517573508 * applyconv_r);
                        temp_sample_r += self.b_r[82]
                            * (0.08557960776024547 - 0.03482514309492527 * applyconv_r);
                        temp_sample_r += self.b_r[83]
                            * (0.02730881850805332 - 0.00514750108411127 * applyconv_r);
                    }
                    2 => {
                        temp_sample_l +=
                            self.b_l[1] * (1.316982503133084 - 0.08140616497621633 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[2] * (1.4722901694991533 - 0.27680278993637253 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[3] * (1.3041010908604496 - 0.3562911343204649 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[4] * (0.8176621047455126 - 0.26808782337659753 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[5] * (0.19868872545506663 - 0.11105517193919669 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[6] * (0.3911590913256704 - 0.1263062200268268 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[7] * (0.7688189155934357 - 0.4087984950040314 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[8] * (0.8714686178268034 - 0.595295604880006 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[9] * (0.7950457593256367 - 0.608770475516118 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[10] * (0.6165301762240631 - 0.47662851438557335 * applyconv_l);
                        temp_sample_l -= self.b_l[11]
                            * (0.40718195794382067 - 0.24955839378539713 * applyconv_l);
                        temp_sample_l -= self.b_l[12]
                            * (0.31794900040616203 - 0.04169792259600613 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[13] * (0.41075032540217843 + 0.0036848399607628 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[14] * (0.5690135292217067 - 0.11027360805893105 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[15] * (0.6244322239188926 - 0.22198075154245228 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[16] * (0.534628567231292 - 0.22933544545324852 * applyconv_l);
                        temp_sample_l -= self.b_l[17]
                            * (0.34441703361995046 - 0.12956809502269492 * applyconv_l);
                        temp_sample_l -= self.b_l[18]
                            * (0.13947052337867882 + 0.00339775055962799 * applyconv_l);
                        temp_sample_l += self.b_l[19]
                            * (0.03771252648928484 - 0.10863931549251718 * applyconv_l);
                        temp_sample_l += self.b_l[20]
                            * (0.18280210770271693 - 0.17413646599296417 * applyconv_l);
                        temp_sample_l += self.b_l[21]
                            * (0.24621986701761467 - 0.14547053270435095 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[22] * (0.2234707514273736 - 0.02493869490104031 * applyconv_l);
                        temp_sample_l += self.b_l[23]
                            * (0.14346348482123716 + 0.11284054747963246 * applyconv_l);
                        temp_sample_l += self.b_l[24]
                            * (0.00834364862916028 + 0.24284684053733926 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[25] * (0.11559740296078347 - 0.3262305443530454 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[26] * (0.1806760456128306 - 0.3231148155112248 * applyconv_l);
                        temp_sample_l -= self.b_l[27]
                            * (0.22927997789035612 - 0.26991539052832925 * applyconv_l);
                        temp_sample_l -= self.b_l[28]
                            * (0.28487666578669446 - 0.22437227250279349 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[29] * (0.3199297303715384 - 0.15289876100963865 * applyconv_l);
                        temp_sample_l -= self.b_l[30]
                            * (0.35174606303520733 - 0.05656293023086628 * applyconv_l);
                        temp_sample_l -= self.b_l[31]
                            * (0.36894898011375254 + 0.04333925421463558 * applyconv_l);
                        temp_sample_l -= self.b_l[32]
                            * (0.32567576055307507 + 0.14594589410921388 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[33] * (0.27440135050585784 + 0.1552966739812252 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[34] * (0.2199897378507809 + 0.05083553737157104 * applyconv_l);
                        temp_sample_l -= self.b_l[35]
                            * (0.10323624876862457 - 0.04651829594199963 * applyconv_l);
                        temp_sample_l += self.b_l[36]
                            * (0.02091603687851074 + 0.12000046818439322 * applyconv_l);
                        temp_sample_l += self.b_l[37]
                            * (0.11344930914138468 + 0.17697142512225839 * applyconv_l);
                        temp_sample_l += self.b_l[38]
                            * (0.22766779627643968 + 0.13645102964003858 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[39] * (0.3837830995363823 - 0.01997653307333791 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[40] * (0.5278940080456808 - 0.21409137428422448 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[41] * (0.5544463029693828 - 0.32331980931576626 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[42] * (0.423332376692646 - 0.2685584746304428 * applyconv_l);
                        temp_sample_l += self.b_l[43]
                            * (0.21942831522035078 - 0.12051365248820624 * applyconv_l);
                        temp_sample_l -= self.b_l[44]
                            * (0.00584169427830633 - 0.03706970171280329 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[45] * (0.2427979912466035 - 0.17296440491477982 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[46] * (0.40173760787507085 - 0.2171798983516335 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[47] * (0.43930035724188155 - 0.164259284813782 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[48] * (0.4106776593404181 - 0.10390115786636855 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[49] * (0.34409235547165967 - 0.0726815937741192 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[50] * (0.2654288312256815 - 0.05483457497365785 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[51] * (0.220247547761388 - 0.06484897950087598 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[52] * (0.20394367993632415 - 0.0874630973195218 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[53] * (0.17565242431124092 - 0.0761130953807876 * applyconv_l);
                        temp_sample_l -= self.b_l[54]
                            * (0.10116623231246825 - 0.00642818706295112 * applyconv_l);
                        temp_sample_l -= self.b_l[55]
                            * (0.00782648272053632 + 0.08004141267685004 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[56] * (0.05059046006747323 - 0.1243667638754849 * applyconv_l);
                        temp_sample_l += self.b_l[57]
                            * (0.06241531553254467 - 0.11530779547021434 * applyconv_l);
                        temp_sample_l += self.b_l[58]
                            * (0.04952694587101836 - 0.08340945324333944 * applyconv_l);
                        temp_sample_l += self.b_l[59]
                            * (0.00843873294401687 - 0.03279659052562903 * applyconv_l);
                        temp_sample_l -= self.b_l[60]
                            * (0.05161338949440241 - 0.03428181149163798 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[61] * (0.08165520146902012 - 0.0819674609228311 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[62] * (0.0663953284993532 - 0.0979746278189633 * applyconv_l);
                        temp_sample_l -= self.b_l[63]
                            * (0.02953430910661621 - 0.09175612938515763 * applyconv_l);
                        temp_sample_l += self.b_l[64]
                            * (0.00741058547442938 + 0.05442091048731967 * applyconv_l);
                        temp_sample_l += self.b_l[65]
                            * (0.01832866125391727 + 0.00306243693643687 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[66] * (0.00526964230373573 - 0.0436410266113641 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[67] * (0.003009843738482 + 0.0974273784127888 * applyconv_l);
                        temp_sample_l -= self.b_l[68]
                            * (0.00413616769576694 + 0.14380661694523073 * applyconv_l);
                        temp_sample_l -= self.b_l[69]
                            * (0.00588769034931419 + 0.16012843578892538 * applyconv_l);
                        temp_sample_l -= self.b_l[70]
                            * (0.00688588239450581 + 0.14074464279305798 * applyconv_l);
                        temp_sample_l -= self.b_l[71]
                            * (0.02277307992926315 + 0.07914752191801366 * applyconv_l);
                        temp_sample_l -= self.b_l[72]
                            * (0.04627166091180877 - 0.00192787268067208 * applyconv_l);
                        temp_sample_l -= self.b_l[73]
                            * (0.05562045897455786 - 0.05932868727665747 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[74] * (0.05134243784922165 - 0.0824533479886809 * applyconv_l);
                        temp_sample_l -= self.b_l[75]
                            * (0.04719409472239919 - 0.07498680629253825 * applyconv_l);
                        temp_sample_l -= self.b_l[76]
                            * (0.05889738914266415 - 0.06116127018043697 * applyconv_l);
                        temp_sample_l -= self.b_l[77]
                            * (0.09428363535111127 - 0.06535868867863834 * applyconv_l);
                        temp_sample_l -= self.b_l[78]
                            * (0.15181756953225126 - 0.08982979655234427 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[79] * (0.2087896945603667 - 0.10761070891499538 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[80] * (0.2264788558181379 - 0.08462542510349125 * applyconv_l);
                        temp_sample_l -= self.b_l[81]
                            * (0.19723482443646323 - 0.02665160920736287 * applyconv_l);
                        temp_sample_l -= self.b_l[82]
                            * (0.16441643451155163 + 0.02314691954338197 * applyconv_l);
                        temp_sample_l -= self.b_l[83]
                            * (0.15201914054931515 + 0.04424903493886839 * applyconv_l);
                        temp_sample_l -= self.b_l[84]
                            * (0.15454370641307855 + 0.04223203797913008 * applyconv_l);
                        temp_sample_r +=
                            self.b_r[1] * (1.316982503133084 - 0.08140616497621633 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[2] * (1.4722901694991533 - 0.27680278993637253 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[3] * (1.3041010908604496 - 0.3562911343204649 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[4] * (0.8176621047455126 - 0.26808782337659753 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[5] * (0.19868872545506663 - 0.11105517193919669 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[6] * (0.3911590913256704 - 0.1263062200268268 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[7] * (0.7688189155934357 - 0.4087984950040314 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[8] * (0.8714686178268034 - 0.595295604880006 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[9] * (0.7950457593256367 - 0.608770475516118 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[10] * (0.6165301762240631 - 0.47662851438557335 * applyconv_r);
                        temp_sample_r -= self.b_r[11]
                            * (0.40718195794382067 - 0.24955839378539713 * applyconv_r);
                        temp_sample_r -= self.b_r[12]
                            * (0.31794900040616203 - 0.04169792259600613 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[13] * (0.41075032540217843 + 0.0036848399607628 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[14] * (0.5690135292217067 - 0.11027360805893105 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[15] * (0.6244322239188926 - 0.22198075154245228 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[16] * (0.534628567231292 - 0.22933544545324852 * applyconv_r);
                        temp_sample_r -= self.b_r[17]
                            * (0.34441703361995046 - 0.12956809502269492 * applyconv_r);
                        temp_sample_r -= self.b_r[18]
                            * (0.13947052337867882 + 0.00339775055962799 * applyconv_r);
                        temp_sample_r += self.b_r[19]
                            * (0.03771252648928484 - 0.10863931549251718 * applyconv_r);
                        temp_sample_r += self.b_r[20]
                            * (0.18280210770271693 - 0.17413646599296417 * applyconv_r);
                        temp_sample_r += self.b_r[21]
                            * (0.24621986701761467 - 0.14547053270435095 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[22] * (0.2234707514273736 - 0.02493869490104031 * applyconv_r);
                        temp_sample_r += self.b_r[23]
                            * (0.14346348482123716 + 0.11284054747963246 * applyconv_r);
                        temp_sample_r += self.b_r[24]
                            * (0.00834364862916028 + 0.24284684053733926 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[25] * (0.11559740296078347 - 0.3262305443530454 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[26] * (0.1806760456128306 - 0.3231148155112248 * applyconv_r);
                        temp_sample_r -= self.b_r[27]
                            * (0.22927997789035612 - 0.26991539052832925 * applyconv_r);
                        temp_sample_r -= self.b_r[28]
                            * (0.28487666578669446 - 0.22437227250279349 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[29] * (0.3199297303715384 - 0.15289876100963865 * applyconv_r);
                        temp_sample_r -= self.b_r[30]
                            * (0.35174606303520733 - 0.05656293023086628 * applyconv_r);
                        temp_sample_r -= self.b_r[31]
                            * (0.36894898011375254 + 0.04333925421463558 * applyconv_r);
                        temp_sample_r -= self.b_r[32]
                            * (0.32567576055307507 + 0.14594589410921388 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[33] * (0.27440135050585784 + 0.1552966739812252 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[34] * (0.2199897378507809 + 0.05083553737157104 * applyconv_r);
                        temp_sample_r -= self.b_r[35]
                            * (0.10323624876862457 - 0.04651829594199963 * applyconv_r);
                        temp_sample_r += self.b_r[36]
                            * (0.02091603687851074 + 0.12000046818439322 * applyconv_r);
                        temp_sample_r += self.b_r[37]
                            * (0.11344930914138468 + 0.17697142512225839 * applyconv_r);
                        temp_sample_r += self.b_r[38]
                            * (0.22766779627643968 + 0.13645102964003858 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[39] * (0.3837830995363823 - 0.01997653307333791 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[40] * (0.5278940080456808 - 0.21409137428422448 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[41] * (0.5544463029693828 - 0.32331980931576626 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[42] * (0.423332376692646 - 0.2685584746304428 * applyconv_r);
                        temp_sample_r += self.b_r[43]
                            * (0.21942831522035078 - 0.12051365248820624 * applyconv_r);
                        temp_sample_r -= self.b_r[44]
                            * (0.00584169427830633 - 0.03706970171280329 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[45] * (0.2427979912466035 - 0.17296440491477982 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[46] * (0.40173760787507085 - 0.2171798983516335 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[47] * (0.43930035724188155 - 0.164259284813782 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[48] * (0.4106776593404181 - 0.10390115786636855 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[49] * (0.34409235547165967 - 0.0726815937741192 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[50] * (0.2654288312256815 - 0.05483457497365785 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[51] * (0.220247547761388 - 0.06484897950087598 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[52] * (0.20394367993632415 - 0.0874630973195218 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[53] * (0.17565242431124092 - 0.0761130953807876 * applyconv_r);
                        temp_sample_r -= self.b_r[54]
                            * (0.10116623231246825 - 0.00642818706295112 * applyconv_r);
                        temp_sample_r -= self.b_r[55]
                            * (0.00782648272053632 + 0.08004141267685004 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[56] * (0.05059046006747323 - 0.1243667638754849 * applyconv_r);
                        temp_sample_r += self.b_r[57]
                            * (0.06241531553254467 - 0.11530779547021434 * applyconv_r);
                        temp_sample_r += self.b_r[58]
                            * (0.04952694587101836 - 0.08340945324333944 * applyconv_r);
                        temp_sample_r += self.b_r[59]
                            * (0.00843873294401687 - 0.03279659052562903 * applyconv_r);
                        temp_sample_r -= self.b_r[60]
                            * (0.05161338949440241 - 0.03428181149163798 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[61] * (0.08165520146902012 - 0.0819674609228311 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[62] * (0.0663953284993532 - 0.0979746278189633 * applyconv_r);
                        temp_sample_r -= self.b_r[63]
                            * (0.02953430910661621 - 0.09175612938515763 * applyconv_r);
                        temp_sample_r += self.b_r[64]
                            * (0.00741058547442938 + 0.05442091048731967 * applyconv_r);
                        temp_sample_r += self.b_r[65]
                            * (0.01832866125391727 + 0.00306243693643687 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[66] * (0.00526964230373573 - 0.0436410266113641 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[67] * (0.003009843738482 + 0.0974273784127888 * applyconv_r);
                        temp_sample_r -= self.b_r[68]
                            * (0.00413616769576694 + 0.14380661694523073 * applyconv_r);
                        temp_sample_r -= self.b_r[69]
                            * (0.00588769034931419 + 0.16012843578892538 * applyconv_r);
                        temp_sample_r -= self.b_r[70]
                            * (0.00688588239450581 + 0.14074464279305798 * applyconv_r);
                        temp_sample_r -= self.b_r[71]
                            * (0.02277307992926315 + 0.07914752191801366 * applyconv_r);
                        temp_sample_r -= self.b_r[72]
                            * (0.04627166091180877 - 0.00192787268067208 * applyconv_r);
                        temp_sample_r -= self.b_r[73]
                            * (0.05562045897455786 - 0.05932868727665747 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[74] * (0.05134243784922165 - 0.0824533479886809 * applyconv_r);
                        temp_sample_r -= self.b_r[75]
                            * (0.04719409472239919 - 0.07498680629253825 * applyconv_r);
                        temp_sample_r -= self.b_r[76]
                            * (0.05889738914266415 - 0.06116127018043697 * applyconv_r);
                        temp_sample_r -= self.b_r[77]
                            * (0.09428363535111127 - 0.06535868867863834 * applyconv_r);
                        temp_sample_r -= self.b_r[78]
                            * (0.15181756953225126 - 0.08982979655234427 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[79] * (0.2087896945603667 - 0.10761070891499538 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[80] * (0.2264788558181379 - 0.08462542510349125 * applyconv_r);
                        temp_sample_r -= self.b_r[81]
                            * (0.19723482443646323 - 0.02665160920736287 * applyconv_r);
                        temp_sample_r -= self.b_r[82]
                            * (0.16441643451155163 + 0.02314691954338197 * applyconv_r);
                        temp_sample_r -= self.b_r[83]
                            * (0.15201914054931515 + 0.04424903493886839 * applyconv_r);
                        temp_sample_r -= self.b_r[84]
                            * (0.15454370641307855 + 0.04223203797913008 * applyconv_r);
                    }
                    3 => {
                        temp_sample_l +=
                            self.b_l[1] * (1.3040658477616744 - 0.01410622186823351 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[2] * (1.0935097415437356 + 0.34478044709202327 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[3] * (0.5228551005993826 + 0.8422584283736357 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[4] * (0.00018126260714707 - 1.0244653798905812 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[5] * (0.34943699771860115 - 0.8409470956779002 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[6] * (0.5306804840793728 - 0.49231169327705593 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[7] * (0.486316694067924 - 0.0896511176622361 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[8] * (0.2809920194701413 + 0.23921137841068607 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[9] * (0.10333290012666248 + 0.3505896268732148 * applyconv_l);
                        temp_sample_l -= self.b_l[10]
                            * (0.06605032198166226 + 0.23447405567823365 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[11] * (0.1048580866126173 + 0.05025985449763527 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[12] * (0.1323119097301491 - 0.05484648240248013 * applyconv_l);
                        temp_sample_l -= self.b_l[13]
                            * (0.12926184767180304 - 0.04054223744746116 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[14] * (0.1380269673983946 + 0.01876754906568237 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[15] * (0.16548980700926913 + 0.0677213075877117 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[16] * (0.14469310965751475 + 0.1059092884097878 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[17] * (0.0783845739609331 + 0.13120101199677947 * applyconv_l);
                        temp_sample_l -= self.b_l[18]
                            * (0.05123031606187391 + 0.13883400806512292 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[19] * (0.0890610348193985 + 0.07840461228402337 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[20] * (0.1393926552262524 + 0.01194366471800457 * applyconv_l);
                        temp_sample_l -= self.b_l[21]
                            * (0.14957600717294034 + 0.07687598594361914 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[22] * (0.1411270865404709 + 0.20118461131186977 * applyconv_l);
                        temp_sample_l -= self.b_l[23]
                            * (0.14961020766492997 + 0.30005716443826147 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[24] * (0.1613038222465227 + 0.40459872030013055 * applyconv_l);
                        temp_sample_l -= self.b_l[25]
                            * (0.15679868471080052 + 0.47292767226083465 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[26] * (0.16456530552807727 + 0.4518212147166648 * applyconv_l);
                        temp_sample_l -= self.b_l[27]
                            * (0.16852385701909278 + 0.38272684270752266 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[28] * (0.1331756276096685 + 0.2882958027367077 * applyconv_l);
                        temp_sample_l -= self.b_l[29]
                            * (0.09396196532150952 + 0.18886898332071317 * applyconv_l);
                        temp_sample_l -= self.b_l[30]
                            * (0.10133496956734221 + 0.11158788414137354 * applyconv_l);
                        temp_sample_l -= self.b_l[31]
                            * (0.16097596389376778 + 0.02621299102374547 * applyconv_l);
                        temp_sample_l -= self.b_l[32]
                            * (0.21419006394821866 - 0.03585678078834797 * applyconv_l);
                        temp_sample_l -= self.b_l[33]
                            * (0.21273234570555244 - 0.02574469802924526 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[34] * (0.1693494879870783 + 0.01354331184333835 * applyconv_l);
                        temp_sample_l -= self.b_l[35]
                            * (0.11970436472852493 + 0.04242183865883427 * applyconv_l);
                        temp_sample_l -= self.b_l[36]
                            * (0.09329023656747724 + 0.06890873292358397 * applyconv_l);
                        temp_sample_l -= self.b_l[37]
                            * (0.10255328436608116 + 0.11482972519137427 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[38] * (0.1388322335279681 + 0.1801601443143884 * applyconv_l);
                        temp_sample_l -= self.b_l[39]
                            * (0.16532844286979087 + 0.24521957638633446 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[40] * (0.16254607738965438 + 0.2566947209757248 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[41] * (0.15353207135544752 + 0.1504806468291273 * applyconv_l);
                        temp_sample_l -= self.b_l[42]
                            * (0.13039046390746015 - 0.00200335414623601 * applyconv_l);
                        temp_sample_l -= self.b_l[43]
                            * (0.06707245032180627 - 0.06498125592578702 * applyconv_l);
                        temp_sample_l += self.b_l[44]
                            * (0.01427326441869788 + 0.01940451360783622 * applyconv_l);
                        temp_sample_l += self.b_l[45]
                            * (0.06151238306578224 - 0.07335755969763329 * applyconv_l);
                        temp_sample_l += self.b_l[46]
                            * (0.04685840498892526 - 0.14258849371688248 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[47] * (0.00950136304466093 + 0.1437935470766513 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[48] * (0.06245771575493557 + 0.0763971858634611 * applyconv_l);
                        temp_sample_l -= self.b_l[49]
                            * (0.07159593175777741 - 0.00595536565276915 * applyconv_l);
                        temp_sample_l -= self.b_l[50]
                            * (0.03167929390245019 - 0.03856769526301793 * applyconv_l);
                        temp_sample_l += self.b_l[51]
                            * (0.01890898565110766 + 0.00760539424271147 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[52] * (0.0492616113783224 - 0.0641101443005339 * applyconv_l);
                        temp_sample_l += self.b_l[53]
                            * (0.05768814623421683 - 0.15068618173358578 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[54] * (0.06144258297076708 - 0.212006363291203 * applyconv_l);
                        temp_sample_l += self.b_l[55]
                            * (0.06348341960185613 - 0.19620269813094307 * applyconv_l);
                        temp_sample_l += self.b_l[56]
                            * (0.04877736350310589 - 0.11864999881200111 * applyconv_l);
                        temp_sample_l += self.b_l[57]
                            * (0.01010950997574472 - 0.02630070679113791 * applyconv_l);
                        temp_sample_l -= self.b_l[58]
                            * (0.02929178864801191 - 0.04439260202207482 * applyconv_l);
                        temp_sample_l -= self.b_l[59]
                            * (0.03484517126321562 - 0.04508635396034735 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[60] * (0.0054717678043761 - 0.00205637806941426 * applyconv_l);
                        temp_sample_l += self.b_l[61]
                            * (0.02278296865283977 - 0.00063732526427685 * applyconv_l);
                        temp_sample_l += self.b_l[62]
                            * (0.02688982591366477 + 0.05333738901586284 * applyconv_l);
                        temp_sample_l += self.b_l[63]
                            * (0.01942012754957055 + 0.10942832669749143 * applyconv_l);
                        temp_sample_l += self.b_l[64]
                            * (0.01572585258756565 + 0.11189204189054594 * applyconv_l);
                        temp_sample_l += self.b_l[65]
                            * (0.01490550715016034 + 0.04449822818925343 * applyconv_l);
                        temp_sample_l += self.b_l[66]
                            * (0.01715683226376727 - 0.06944648050933899 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[67] * (0.02822659878011318 - 0.1784365216013282 * applyconv_l);
                        temp_sample_l += self.b_l[68]
                            * (0.03758307610456144 - 0.21986013433664692 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[69] * (0.03275008021608433 - 0.1586987867611217 * applyconv_l);
                        temp_sample_l += self.b_l[70]
                            * (0.01855749786752354 - 0.02337224995718105 * applyconv_l);
                        temp_sample_l += self.b_l[71]
                            * (0.00217095395782931 + 0.10971764224593601 * applyconv_l);
                        temp_sample_l -= self.b_l[72]
                            * (0.01851381451105007 - 0.17214910008793413 * applyconv_l);
                        temp_sample_l -= self.b_l[73]
                            * (0.04722574936345419 - 0.14341588977845254 * applyconv_l);
                        temp_sample_l -= self.b_l[74]
                            * (0.07151540514482006 - 0.04684695724814321 * applyconv_l);
                        temp_sample_l -= self.b_l[75]
                            * (0.06827195484995092 + 0.07022207121861397 * applyconv_l);
                        temp_sample_l -= self.b_l[76]
                            * (0.03290227240464227 + 0.16328400808152735 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[77] * (0.01043861198275382 - 0.2018448612607628 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[78] * (0.03236563559476477 - 0.1712582130638092 * applyconv_l);
                        temp_sample_l += self.b_l[79]
                            * (0.02040121529932702 - 0.09103660189829657 * applyconv_l);
                        temp_sample_l -= self.b_l[80]
                            * (0.00509649513318102 + 0.01170360991547489 * applyconv_l);
                        temp_sample_l -= self.b_l[81]
                            * (0.01388353426600228 - 0.03588955538451771 * applyconv_l);
                        temp_sample_l -= self.b_l[82]
                            * (0.00523671715033842 - 0.07068798057534148 * applyconv_l);
                        temp_sample_l += self.b_l[83]
                            * (0.00665852487721137 + 0.11666210640054926 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[84] * (0.0159354083293929 + 0.15844892856402149 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[85] * (0.02080509201836796 + 0.1718627442006585 * applyconv_l);
                        temp_sample_r +=
                            self.b_r[1] * (1.3040658477616744 - 0.01410622186823351 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[2] * (1.0935097415437356 + 0.34478044709202327 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[3] * (0.5228551005993826 + 0.8422584283736357 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[4] * (0.00018126260714707 - 1.0244653798905812 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[5] * (0.34943699771860115 - 0.8409470956779002 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[6] * (0.5306804840793728 - 0.49231169327705593 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[7] * (0.486316694067924 - 0.0896511176622361 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[8] * (0.2809920194701413 + 0.23921137841068607 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[9] * (0.10333290012666248 + 0.3505896268732148 * applyconv_r);
                        temp_sample_r -= self.b_r[10]
                            * (0.06605032198166226 + 0.23447405567823365 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[11] * (0.1048580866126173 + 0.05025985449763527 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[12] * (0.1323119097301491 - 0.05484648240248013 * applyconv_r);
                        temp_sample_r -= self.b_r[13]
                            * (0.12926184767180304 - 0.04054223744746116 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[14] * (0.1380269673983946 + 0.01876754906568237 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[15] * (0.16548980700926913 + 0.0677213075877117 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[16] * (0.14469310965751475 + 0.1059092884097878 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[17] * (0.0783845739609331 + 0.13120101199677947 * applyconv_r);
                        temp_sample_r -= self.b_r[18]
                            * (0.05123031606187391 + 0.13883400806512292 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[19] * (0.0890610348193985 + 0.07840461228402337 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[20] * (0.1393926552262524 + 0.01194366471800457 * applyconv_r);
                        temp_sample_r -= self.b_r[21]
                            * (0.14957600717294034 + 0.07687598594361914 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[22] * (0.1411270865404709 + 0.20118461131186977 * applyconv_r);
                        temp_sample_r -= self.b_r[23]
                            * (0.14961020766492997 + 0.30005716443826147 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[24] * (0.1613038222465227 + 0.40459872030013055 * applyconv_r);
                        temp_sample_r -= self.b_r[25]
                            * (0.15679868471080052 + 0.47292767226083465 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[26] * (0.16456530552807727 + 0.4518212147166648 * applyconv_r);
                        temp_sample_r -= self.b_r[27]
                            * (0.16852385701909278 + 0.38272684270752266 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[28] * (0.1331756276096685 + 0.2882958027367077 * applyconv_r);
                        temp_sample_r -= self.b_r[29]
                            * (0.09396196532150952 + 0.18886898332071317 * applyconv_r);
                        temp_sample_r -= self.b_r[30]
                            * (0.10133496956734221 + 0.11158788414137354 * applyconv_r);
                        temp_sample_r -= self.b_r[31]
                            * (0.16097596389376778 + 0.02621299102374547 * applyconv_r);
                        temp_sample_r -= self.b_r[32]
                            * (0.21419006394821866 - 0.03585678078834797 * applyconv_r);
                        temp_sample_r -= self.b_r[33]
                            * (0.21273234570555244 - 0.02574469802924526 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[34] * (0.1693494879870783 + 0.01354331184333835 * applyconv_r);
                        temp_sample_r -= self.b_r[35]
                            * (0.11970436472852493 + 0.04242183865883427 * applyconv_r);
                        temp_sample_r -= self.b_r[36]
                            * (0.09329023656747724 + 0.06890873292358397 * applyconv_r);
                        temp_sample_r -= self.b_r[37]
                            * (0.10255328436608116 + 0.11482972519137427 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[38] * (0.1388322335279681 + 0.1801601443143884 * applyconv_r);
                        temp_sample_r -= self.b_r[39]
                            * (0.16532844286979087 + 0.24521957638633446 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[40] * (0.16254607738965438 + 0.2566947209757248 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[41] * (0.15353207135544752 + 0.1504806468291273 * applyconv_r);
                        temp_sample_r -= self.b_r[42]
                            * (0.13039046390746015 - 0.00200335414623601 * applyconv_r);
                        temp_sample_r -= self.b_r[43]
                            * (0.06707245032180627 - 0.06498125592578702 * applyconv_r);
                        temp_sample_r += self.b_r[44]
                            * (0.01427326441869788 + 0.01940451360783622 * applyconv_r);
                        temp_sample_r += self.b_r[45]
                            * (0.06151238306578224 - 0.07335755969763329 * applyconv_r);
                        temp_sample_r += self.b_r[46]
                            * (0.04685840498892526 - 0.14258849371688248 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[47] * (0.00950136304466093 + 0.1437935470766513 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[48] * (0.06245771575493557 + 0.0763971858634611 * applyconv_r);
                        temp_sample_r -= self.b_r[49]
                            * (0.07159593175777741 - 0.00595536565276915 * applyconv_r);
                        temp_sample_r -= self.b_r[50]
                            * (0.03167929390245019 - 0.03856769526301793 * applyconv_r);
                        temp_sample_r += self.b_r[51]
                            * (0.01890898565110766 + 0.00760539424271147 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[52] * (0.0492616113783224 - 0.0641101443005339 * applyconv_r);
                        temp_sample_r += self.b_r[53]
                            * (0.05768814623421683 - 0.15068618173358578 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[54] * (0.06144258297076708 - 0.212006363291203 * applyconv_r);
                        temp_sample_r += self.b_r[55]
                            * (0.06348341960185613 - 0.19620269813094307 * applyconv_r);
                        temp_sample_r += self.b_r[56]
                            * (0.04877736350310589 - 0.11864999881200111 * applyconv_r);
                        temp_sample_r += self.b_r[57]
                            * (0.01010950997574472 - 0.02630070679113791 * applyconv_r);
                        temp_sample_r -= self.b_r[58]
                            * (0.02929178864801191 - 0.04439260202207482 * applyconv_r);
                        temp_sample_r -= self.b_r[59]
                            * (0.03484517126321562 - 0.04508635396034735 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[60] * (0.0054717678043761 - 0.00205637806941426 * applyconv_r);
                        temp_sample_r += self.b_r[61]
                            * (0.02278296865283977 - 0.00063732526427685 * applyconv_r);
                        temp_sample_r += self.b_r[62]
                            * (0.02688982591366477 + 0.05333738901586284 * applyconv_r);
                        temp_sample_r += self.b_r[63]
                            * (0.01942012754957055 + 0.10942832669749143 * applyconv_r);
                        temp_sample_r += self.b_r[64]
                            * (0.01572585258756565 + 0.11189204189054594 * applyconv_r);
                        temp_sample_r += self.b_r[65]
                            * (0.01490550715016034 + 0.04449822818925343 * applyconv_r);
                        temp_sample_r += self.b_r[66]
                            * (0.01715683226376727 - 0.06944648050933899 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[67] * (0.02822659878011318 - 0.1784365216013282 * applyconv_r);
                        temp_sample_r += self.b_r[68]
                            * (0.03758307610456144 - 0.21986013433664692 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[69] * (0.03275008021608433 - 0.1586987867611217 * applyconv_r);
                        temp_sample_r += self.b_r[70]
                            * (0.01855749786752354 - 0.02337224995718105 * applyconv_r);
                        temp_sample_r += self.b_r[71]
                            * (0.00217095395782931 + 0.10971764224593601 * applyconv_r);
                        temp_sample_r -= self.b_r[72]
                            * (0.01851381451105007 - 0.17214910008793413 * applyconv_r);
                        temp_sample_r -= self.b_r[73]
                            * (0.04722574936345419 - 0.14341588977845254 * applyconv_r);
                        temp_sample_r -= self.b_r[74]
                            * (0.07151540514482006 - 0.04684695724814321 * applyconv_r);
                        temp_sample_r -= self.b_r[75]
                            * (0.06827195484995092 + 0.07022207121861397 * applyconv_r);
                        temp_sample_r -= self.b_r[76]
                            * (0.03290227240464227 + 0.16328400808152735 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[77] * (0.01043861198275382 - 0.2018448612607628 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[78] * (0.03236563559476477 - 0.1712582130638092 * applyconv_r);
                        temp_sample_r += self.b_r[79]
                            * (0.02040121529932702 - 0.09103660189829657 * applyconv_r);
                        temp_sample_r -= self.b_r[80]
                            * (0.00509649513318102 + 0.01170360991547489 * applyconv_r);
                        temp_sample_r -= self.b_r[81]
                            * (0.01388353426600228 - 0.03588955538451771 * applyconv_r);
                        temp_sample_r -= self.b_r[82]
                            * (0.00523671715033842 - 0.07068798057534148 * applyconv_r);
                        temp_sample_r += self.b_r[83]
                            * (0.00665852487721137 + 0.11666210640054926 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[84] * (0.0159354083293929 + 0.15844892856402149 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[85] * (0.02080509201836796 + 0.1718627442006585 * applyconv_r);
                    }
                    4 => {
                        temp_sample_l +=
                            self.b_l[1] * (1.3181968080140456 + 0.00362521700518292 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[2] * (1.3773828412612792 + 0.14134596126256205 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[3] * (1.0995763722531162 + 0.33199581815501555 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[4] * (0.6202535889965626 + 0.3747604204208814 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[5] * (0.12926194402137478 + 0.2470265556840676 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[6] * (0.289279850113676 - 0.13289168298307708 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[7] * (0.5651814633903345 - 0.11026641793526121 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[8] * (0.5984320069681507 - 0.1013990923215427 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[9] * (0.45219971861789204 - 0.1331335525590316 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[10] * (0.3252049003233135 - 0.29009061730364216 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[11] * (0.2977313187244291 - 0.4530749535699667 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[12] * (0.31738895975218867 - 0.4319859195892892 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[13] * (0.33336150604703757 - 0.2424041285027403 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[14] * (0.3246163844204215 - 0.02779297492397464 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[15] * (0.2781282947378777 + 0.15565718905032455 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[16] * (0.19413454458668097 + 0.320876935351886 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[17] * (0.12378036344480114 + 0.3773657595679416 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[18] * (0.12550494837257106 + 0.255938111427223 * applyconv_l);
                        temp_sample_l -= self.b_l[19]
                            * (0.17725736033713696 + 0.07708896413593636 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[20] * (0.2202369964770067 - 0.01600371273599124 * applyconv_l);
                        temp_sample_l -= self.b_l[21]
                            * (0.21987645486953747 + 0.00973336938352798 * applyconv_l);
                        temp_sample_l -= self.b_l[22]
                            * (0.15014276479707978 + 0.11602269600138954 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[23] * (0.0517652020307356 + 0.20383164255692698 * applyconv_l);
                        temp_sample_l -= self.b_l[24]
                            * (0.04276687165294867 + 0.17785002166834518 * applyconv_l);
                        temp_sample_l -= self.b_l[25]
                            * (0.15951546388137597 + 0.06748854885822464 * applyconv_l);
                        temp_sample_l -= self.b_l[26]
                            * (0.30211952144352616 - 0.03440494237025149 * applyconv_l);
                        temp_sample_l -= self.b_l[27]
                            * (0.36462803375134506 - 0.05874284362202409 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[28] * (0.3228396021937754 + 0.01189623197958362 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[29] * (0.1924517866335072 + 0.1108885838371299 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[30] * (0.0068158956334959 - 0.1631425096345766 * applyconv_l);
                        temp_sample_l += self.b_l[31]
                            * (0.20927798345622584 - 0.16952981620487462 * applyconv_l);
                        temp_sample_l += self.b_l[32]
                            * (0.25638846543430976 - 0.11462562122281153 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[33] * (0.04584495673888605 + 0.0466967122980419 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[34] * (0.2522156197818766 - 0.1925075874170376 * applyconv_l);
                        temp_sample_l -= self.b_l[35]
                            * (0.35662801992424953 - 0.12244680002787561 * applyconv_l);
                        temp_sample_l -= self.b_l[36]
                            * (0.21498114329314663 + 0.12152120956991189 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[37] * (0.00968605571673376 - 0.3059781251285856 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[38] * (0.1802911987061462 - 0.3156938646857678 * applyconv_l);
                        temp_sample_l += self.b_l[39]
                            * (0.22744437185251629 - 0.18028438460422197 * applyconv_l);
                        temp_sample_l += self.b_l[40]
                            * (0.09725687638959078 + 0.05479918522830433 * applyconv_l);
                        temp_sample_l -= self.b_l[41]
                            * (0.17970389267353537 - 0.29222750363124067 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[42] * (0.4237196970476302 - 0.34924957781842314 * applyconv_l);
                        temp_sample_l -= self.b_l[43]
                            * (0.43313266755788055 - 0.11503731970288061 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[44] * (0.221781656278518 + 0.25002925550036226 * applyconv_l);
                        temp_sample_l -= self.b_l[45]
                            * (0.00410198176852576 + 0.43283281457037676 * applyconv_l);
                        temp_sample_l += self.b_l[46]
                            * (0.09072426344812032 - 0.35318250460706446 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[47] * (0.0840583918396514 - 0.16936391987143717 * applyconv_l);
                        temp_sample_l -= self.b_l[48]
                            * (0.01110419756114383 - 0.01247164991313877 * applyconv_l);
                        temp_sample_l -= self.b_l[49]
                            * (0.18593334646855278 - 0.14513260199423966 * applyconv_l);
                        temp_sample_l -= self.b_l[50]
                            * (0.33665010871497486 - 0.14456206192169668 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[51] * (0.3264496849143938 + 0.01594380759082303 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[52] * (0.1485543767948543 + 0.23555511219002742 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[53] * (0.05113019250820622 - 0.355566171265952 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[54] * (0.12915754942362243 - 0.285716718257503 * applyconv_l);
                        temp_sample_l += self.b_l[55]
                            * (0.07406865846069306 - 0.10543886479975995 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[56] * (0.0366957381419398 - 0.03194267657582078 * applyconv_l);
                        temp_sample_l -= self.b_l[57]
                            * (0.13429103278009327 - 0.06145796486786051 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[58] * (0.1788402174997464 - 0.00156626902982124 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[59] * (0.1613821222517824 + 0.09402070836837134 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[60] * (0.1086702824525752 + 0.15407963447815898 * applyconv_l);
                        temp_sample_l -= self.b_l[61]
                            * (0.06312416389213464 + 0.11241095544179526 * applyconv_l);
                        temp_sample_l -= self.b_l[62]
                            * (0.05826376574081994 - 0.03635253545701986 * applyconv_l);
                        temp_sample_l -= self.b_l[63]
                            * (0.07991631148258237 - 0.18041947557579863 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[64] * (0.077773975325065 - 0.20817156738202205 * applyconv_l);
                        temp_sample_l -= self.b_l[65]
                            * (0.03812528734394271 - 0.13679963125162486 * applyconv_l);
                        temp_sample_l += self.b_l[66]
                            * (0.00204900323943951 + 0.04009000730101046 * applyconv_l);
                        temp_sample_l += self.b_l[67]
                            * (0.01779599498119764 - 0.04218637577942354 * applyconv_l);
                        temp_sample_l += self.b_l[68]
                            * (0.00950301949319113 - 0.07908911305044238 * applyconv_l);
                        temp_sample_l -= self.b_l[69]
                            * (0.04283600714814891 + 0.02716262334097985 * applyconv_l);
                        temp_sample_l -= self.b_l[70]
                            * (0.14478320837041933 - 0.08823515277628832 * applyconv_l);
                        temp_sample_l -= self.b_l[71]
                            * (0.23250267035795688 - 0.15334197814956568 * applyconv_l);
                        temp_sample_l -= self.b_l[72]
                            * (0.22369031446225857 - 0.08550989980799503 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[73] * (0.11142757883989868 + 0.0832148292825966 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[74] * (0.02752318631713307 - 0.2525290609921297 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[75] * (0.1194002841472749 - 0.34358127205009553 * applyconv_l);
                        temp_sample_l += self.b_l[76]
                            * (0.12702057126698307 - 0.31808560130583663 * applyconv_l);
                        temp_sample_l += self.b_l[77]
                            * (0.03639067777025356 - 0.17970282734717846 * applyconv_l);
                        temp_sample_l -= self.b_l[78]
                            * (0.11389848143835518 + 0.00470616711331971 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[79] * (0.2302407297937431 - 0.09772245468884058 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[80] * (0.243890150611126 - 0.09600959885615798 * applyconv_l);
                        temp_sample_l -= self.b_l[81]
                            * (0.16680269075295703 - 0.05194978963662898 * applyconv_l);
                        temp_sample_l -= self.b_l[82]
                            * (0.05108041495077725 - 0.01796071525570735 * applyconv_l);
                        temp_sample_l += self.b_l[83]
                            * (0.06489835353859555 - 0.00808013770331126 * applyconv_l);
                        temp_sample_l += self.b_l[84]
                            * (0.15481511440233464 - 0.02674063848284838 * applyconv_l);
                        temp_sample_l += self.b_l[85]
                            * (0.18620867857907253 - 0.01786423699465214 * applyconv_l);
                        temp_sample_l += self.b_l[86]
                            * (0.13879832139055756 + 0.01584446839973597 * applyconv_l);
                        temp_sample_l += self.b_l[87]
                            * (0.04878235109120615 + 0.02962866516075816 * applyconv_l);
                        temp_sample_r +=
                            self.b_r[1] * (1.3181968080140456 + 0.00362521700518292 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[2] * (1.3773828412612792 + 0.14134596126256205 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[3] * (1.0995763722531162 + 0.33199581815501555 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[4] * (0.6202535889965626 + 0.3747604204208814 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[5] * (0.12926194402137478 + 0.2470265556840676 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[6] * (0.289279850113676 - 0.13289168298307708 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[7] * (0.5651814633903345 - 0.11026641793526121 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[8] * (0.5984320069681507 - 0.1013990923215427 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[9] * (0.45219971861789204 - 0.1331335525590316 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[10] * (0.3252049003233135 - 0.29009061730364216 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[11] * (0.2977313187244291 - 0.4530749535699667 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[12] * (0.31738895975218867 - 0.4319859195892892 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[13] * (0.33336150604703757 - 0.2424041285027403 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[14] * (0.3246163844204215 - 0.02779297492397464 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[15] * (0.2781282947378777 + 0.15565718905032455 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[16] * (0.19413454458668097 + 0.320876935351886 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[17] * (0.12378036344480114 + 0.3773657595679416 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[18] * (0.12550494837257106 + 0.255938111427223 * applyconv_r);
                        temp_sample_r -= self.b_r[19]
                            * (0.17725736033713696 + 0.07708896413593636 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[20] * (0.2202369964770067 - 0.01600371273599124 * applyconv_r);
                        temp_sample_r -= self.b_r[21]
                            * (0.21987645486953747 + 0.00973336938352798 * applyconv_r);
                        temp_sample_r -= self.b_r[22]
                            * (0.15014276479707978 + 0.11602269600138954 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[23] * (0.0517652020307356 + 0.20383164255692698 * applyconv_r);
                        temp_sample_r -= self.b_r[24]
                            * (0.04276687165294867 + 0.17785002166834518 * applyconv_r);
                        temp_sample_r -= self.b_r[25]
                            * (0.15951546388137597 + 0.06748854885822464 * applyconv_r);
                        temp_sample_r -= self.b_r[26]
                            * (0.30211952144352616 - 0.03440494237025149 * applyconv_r);
                        temp_sample_r -= self.b_r[27]
                            * (0.36462803375134506 - 0.05874284362202409 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[28] * (0.3228396021937754 + 0.01189623197958362 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[29] * (0.1924517866335072 + 0.1108885838371299 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[30] * (0.0068158956334959 - 0.1631425096345766 * applyconv_r);
                        temp_sample_r += self.b_r[31]
                            * (0.20927798345622584 - 0.16952981620487462 * applyconv_r);
                        temp_sample_r += self.b_r[32]
                            * (0.25638846543430976 - 0.11462562122281153 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[33] * (0.04584495673888605 + 0.0466967122980419 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[34] * (0.2522156197818766 - 0.1925075874170376 * applyconv_r);
                        temp_sample_r -= self.b_r[35]
                            * (0.35662801992424953 - 0.12244680002787561 * applyconv_r);
                        temp_sample_r -= self.b_r[36]
                            * (0.21498114329314663 + 0.12152120956991189 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[37] * (0.00968605571673376 - 0.3059781251285856 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[38] * (0.1802911987061462 - 0.3156938646857678 * applyconv_r);
                        temp_sample_r += self.b_r[39]
                            * (0.22744437185251629 - 0.18028438460422197 * applyconv_r);
                        temp_sample_r += self.b_r[40]
                            * (0.09725687638959078 + 0.05479918522830433 * applyconv_r);
                        temp_sample_r -= self.b_r[41]
                            * (0.17970389267353537 - 0.29222750363124067 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[42] * (0.4237196970476302 - 0.34924957781842314 * applyconv_r);
                        temp_sample_r -= self.b_r[43]
                            * (0.43313266755788055 - 0.11503731970288061 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[44] * (0.221781656278518 + 0.25002925550036226 * applyconv_r);
                        temp_sample_r -= self.b_r[45]
                            * (0.00410198176852576 + 0.43283281457037676 * applyconv_r);
                        temp_sample_r += self.b_r[46]
                            * (0.09072426344812032 - 0.35318250460706446 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[47] * (0.0840583918396514 - 0.16936391987143717 * applyconv_r);
                        temp_sample_r -= self.b_r[48]
                            * (0.01110419756114383 - 0.01247164991313877 * applyconv_r);
                        temp_sample_r -= self.b_r[49]
                            * (0.18593334646855278 - 0.14513260199423966 * applyconv_r);
                        temp_sample_r -= self.b_r[50]
                            * (0.33665010871497486 - 0.14456206192169668 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[51] * (0.3264496849143938 + 0.01594380759082303 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[52] * (0.1485543767948543 + 0.23555511219002742 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[53] * (0.05113019250820622 - 0.355566171265952 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[54] * (0.12915754942362243 - 0.285716718257503 * applyconv_r);
                        temp_sample_r += self.b_r[55]
                            * (0.07406865846069306 - 0.10543886479975995 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[56] * (0.0366957381419398 - 0.03194267657582078 * applyconv_r);
                        temp_sample_r -= self.b_r[57]
                            * (0.13429103278009327 - 0.06145796486786051 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[58] * (0.1788402174997464 - 0.00156626902982124 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[59] * (0.1613821222517824 + 0.09402070836837134 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[60] * (0.1086702824525752 + 0.15407963447815898 * applyconv_r);
                        temp_sample_r -= self.b_r[61]
                            * (0.06312416389213464 + 0.11241095544179526 * applyconv_r);
                        temp_sample_r -= self.b_r[62]
                            * (0.05826376574081994 - 0.03635253545701986 * applyconv_r);
                        temp_sample_r -= self.b_r[63]
                            * (0.07991631148258237 - 0.18041947557579863 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[64] * (0.077773975325065 - 0.20817156738202205 * applyconv_r);
                        temp_sample_r -= self.b_r[65]
                            * (0.03812528734394271 - 0.13679963125162486 * applyconv_r);
                        temp_sample_r += self.b_r[66]
                            * (0.00204900323943951 + 0.04009000730101046 * applyconv_r);
                        temp_sample_r += self.b_r[67]
                            * (0.01779599498119764 - 0.04218637577942354 * applyconv_r);
                        temp_sample_r += self.b_r[68]
                            * (0.00950301949319113 - 0.07908911305044238 * applyconv_r);
                        temp_sample_r -= self.b_r[69]
                            * (0.04283600714814891 + 0.02716262334097985 * applyconv_r);
                        temp_sample_r -= self.b_r[70]
                            * (0.14478320837041933 - 0.08823515277628832 * applyconv_r);
                        temp_sample_r -= self.b_r[71]
                            * (0.23250267035795688 - 0.15334197814956568 * applyconv_r);
                        temp_sample_r -= self.b_r[72]
                            * (0.22369031446225857 - 0.08550989980799503 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[73] * (0.11142757883989868 + 0.0832148292825966 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[74] * (0.02752318631713307 - 0.2525290609921297 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[75] * (0.1194002841472749 - 0.34358127205009553 * applyconv_r);
                        temp_sample_r += self.b_r[76]
                            * (0.12702057126698307 - 0.31808560130583663 * applyconv_r);
                        temp_sample_r += self.b_r[77]
                            * (0.03639067777025356 - 0.17970282734717846 * applyconv_r);
                        temp_sample_r -= self.b_r[78]
                            * (0.11389848143835518 + 0.00470616711331971 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[79] * (0.2302407297937431 - 0.09772245468884058 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[80] * (0.243890150611126 - 0.09600959885615798 * applyconv_r);
                        temp_sample_r -= self.b_r[81]
                            * (0.16680269075295703 - 0.05194978963662898 * applyconv_r);
                        temp_sample_r -= self.b_r[82]
                            * (0.05108041495077725 - 0.01796071525570735 * applyconv_r);
                        temp_sample_r += self.b_r[83]
                            * (0.06489835353859555 - 0.00808013770331126 * applyconv_r);
                        temp_sample_r += self.b_r[84]
                            * (0.15481511440233464 - 0.02674063848284838 * applyconv_r);
                        temp_sample_r += self.b_r[85]
                            * (0.18620867857907253 - 0.01786423699465214 * applyconv_r);
                        temp_sample_r += self.b_r[86]
                            * (0.13879832139055756 + 0.01584446839973597 * applyconv_r);
                        temp_sample_r += self.b_r[87]
                            * (0.04878235109120615 + 0.02962866516075816 * applyconv_r);
                    }
                    5 => {
                        temp_sample_l +=
                            self.b_l[1] * (1.4213307061985523 - 0.182709038131045 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[2] * (1.4720968617187382 - 0.27954009590498585 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[3] * (1.346480113312653 - 0.4717834355630196 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[4] * (0.8213380403612458 - 0.41060189990353935 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[5] * (0.216280571204669 - 0.26062442734317454 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[6] * (0.3030671608287788 + 0.10067648425439185 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[7] * (0.6948431317853188 - 0.09655574841702286 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[8] * (0.8832082235698083 - 0.26501644327144314 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[9] * (0.8132614702942372 - 0.31115926837054075 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[10] * (0.5672875904906922 - 0.23304233545561287 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[11] * (0.33340326645198737 - 0.1236136138824018 * applyconv_l);
                        temp_sample_l -= self.b_l[12]
                            * (0.20280263733605616 - 0.03531960962500105 * applyconv_l);
                        temp_sample_l -= self.b_l[13]
                            * (0.15864533788751345 + 0.00355160825317868 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[14] * (0.1254476748055512 + 0.019790104231765 * applyconv_l);
                        temp_sample_l -= self.b_l[15]
                            * (0.06666788902658917 + 0.00188830739903378 * applyconv_l);
                        temp_sample_l += self.b_l[16]
                            * (0.02977793355081072 + 0.02304216615605394 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[17] * (0.12821526330916558 + 0.026362383767778 * applyconv_l);
                        temp_sample_l += self.b_l[18]
                            * (0.19933812710210136 - 0.02932657234709721 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[19] * (0.18346460191225772 - 0.1285958195508063 * applyconv_l);
                        temp_sample_l -= self.b_l[20]
                            * (0.00088697526755385 + 0.15855257539277415 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[21] * (0.2890428671209676 + 0.06226286786982616 * applyconv_l);
                        temp_sample_l -= self.b_l[22]
                            * (0.49133546282552537 - 0.06512851581813534 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[23] * (0.5290801303076305 - 0.13606992188523465 * applyconv_l);
                        temp_sample_l -= self.b_l[24]
                            * (0.45897241332311706 - 0.15527194946346906 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[25] * (0.3553593862992435 - 0.1363477194170344 * applyconv_l);
                        temp_sample_l -= self.b_l[26]
                            * (0.26185269405237693 - 0.08736651482771546 * applyconv_l);
                        temp_sample_l -= self.b_l[27]
                            * (0.19997351944186473 - 0.01714565029656306 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[28] * (0.18894054145105646 + 0.0455761270574005 * applyconv_l);
                        temp_sample_l -= self.b_l[29]
                            * (0.24043993691153928 + 0.05267500387081067 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[30] * (0.2919185287382267 + 0.01922151122971644 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[31] * (0.2939978343058776 - 0.02238952856106585 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[32] * (0.2666221915529416 - 0.07760819463416335 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[33] * (0.2088120666712222 - 0.1193001735447964 * applyconv_l);
                        temp_sample_l -= self.b_l[34]
                            * (0.12916658879944876 - 0.11798638949823513 * applyconv_l);
                        temp_sample_l -= self.b_l[35]
                            * (0.07678815166012012 - 0.06826864734598684 * applyconv_l);
                        temp_sample_l -= self.b_l[36]
                            * (0.08568505484529348 - 0.00510459741104792 * applyconv_l);
                        temp_sample_l -= self.b_l[37]
                            * (0.13613615872486634 + 0.02288223583971244 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[38] * (0.17426657494209266 + 0.0272373722029644 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[39] * (0.1734361926100903 + 0.01412920547179825 * applyconv_l);
                        temp_sample_l -= self.b_l[40]
                            * (0.14548368977428555 - 0.02640418940455951 * applyconv_l);
                        temp_sample_l -= self.b_l[41]
                            * (0.10485295885802372 - 0.06334665781931498 * applyconv_l);
                        temp_sample_l -= self.b_l[42]
                            * (0.06632268974717079 - 0.05960343688612868 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[43] * (0.0691569203988204 - 0.03541337869596061 * applyconv_l);
                        temp_sample_l -= self.b_l[44]
                            * (0.11889611687783583 - 0.02250608307287119 * applyconv_l);
                        temp_sample_l -= self.b_l[45]
                            * (0.14598456370320673 + 0.00280345943128246 * applyconv_l);
                        temp_sample_l -= self.b_l[46]
                            * (0.12312084125613143 + 0.04947283933434576 * applyconv_l);
                        temp_sample_l -= self.b_l[47]
                            * (0.11379940289994711 + 0.06590080966570636 * applyconv_l);
                        temp_sample_l -= self.b_l[48]
                            * (0.12963290754003182 + 0.02597647654256477 * applyconv_l);
                        temp_sample_l -= self.b_l[49]
                            * (0.12723837402978638 - 0.04942071966927938 * applyconv_l);
                        temp_sample_l -= self.b_l[50]
                            * (0.09185015882996231 - 0.10420810015956679 * applyconv_l);
                        temp_sample_l -= self.b_l[51]
                            * (0.04011592913036545 - 0.10234174227772008 * applyconv_l);
                        temp_sample_l += self.b_l[52]
                            * (0.00992597785057113 + 0.05674042373836896 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[53] * (0.04921452178306781 - 0.0022269886711108 * applyconv_l);
                        temp_sample_l += self.b_l[54]
                            * (0.06096504883783566 - 0.04040426549982253 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[55] * (0.041135307187242 - 0.0419014359304996 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[56] * (0.0129269901765465 - 0.01121994018532499 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[57] * (0.0043712313243187 - 0.02482497612289103 * applyconv_l);
                        temp_sample_l -= self.b_l[58]
                            * (0.02090571264211918 - 0.03732746039260295 * applyconv_l);
                        temp_sample_l -= self.b_l[59]
                            * (0.04749751678612051 - 0.02960060937328099 * applyconv_l);
                        temp_sample_l -= self.b_l[60]
                            * (0.07675095194206227 - 0.02241927084099648 * applyconv_l);
                        temp_sample_l -= self.b_l[61]
                            * (0.08879414028581609 - 0.01144281133042115 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[62] * (0.0737885497499953 + 0.02518742701599147 * applyconv_l);
                        temp_sample_l -= self.b_l[63]
                            * (0.04677309194488959 + 0.08984657372223502 * applyconv_l);
                        temp_sample_l -= self.b_l[64]
                            * (0.02911874044176449 + 0.14202665940555093 * applyconv_l);
                        temp_sample_l -= self.b_l[65]
                            * (0.02103564720234969 + 0.14640411976171003 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[66] * (0.0194062642910194 + 0.10867274382865903 * applyconv_l);
                        temp_sample_l -= self.b_l[67]
                            * (0.03965401793931531 + 0.04775225375522835 * applyconv_l);
                        temp_sample_l -= self.b_l[68]
                            * (0.08102486457314527 - 0.03204447425666343 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[69] * (0.11794849372825778 - 0.1275566738269679 * applyconv_l);
                        temp_sample_l -= self.b_l[70]
                            * (0.11946469076758266 - 0.20151394599125422 * applyconv_l);
                        temp_sample_l -= self.b_l[71]
                            * (0.07404630324668053 - 0.21300634351769704 * applyconv_l);
                        temp_sample_l -= self.b_l[72]
                            * (0.00477584437144086 - 0.16864707684978708 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[73] * (0.0592482201437722 + 0.0939465144510945 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[74] * (0.1006098990745737 + 0.00419196431884887 * applyconv_l);
                        temp_sample_l += self.b_l[75]
                            * (0.10817907203844988 - 0.07459664480796091 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[76] * (0.08701102204768002 - 0.1112947743763056 * applyconv_l);
                        temp_sample_l += self.b_l[77]
                            * (0.05673785623180162 - 0.10638640242375266 * applyconv_l);
                        temp_sample_l += self.b_l[78]
                            * (0.02944190197442081 - 0.08499792583420167 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[79] * (0.01570145445652971 - 0.0619045684346532 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[80] * (0.02770233032476748 - 0.0457371313686548 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[81] * (0.0541716045917536 - 0.03965651064634598 * applyconv_l);
                        temp_sample_l += self.b_l[82]
                            * (0.06080831637644498 - 0.02909500789113911 * applyconv_l);
                        temp_sample_r +=
                            self.b_r[1] * (1.4213307061985523 - 0.182709038131045 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[2] * (1.4720968617187382 - 0.27954009590498585 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[3] * (1.346480113312653 - 0.4717834355630196 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[4] * (0.8213380403612458 - 0.41060189990353935 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[5] * (0.216280571204669 - 0.26062442734317454 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[6] * (0.3030671608287788 + 0.10067648425439185 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[7] * (0.6948431317853188 - 0.09655574841702286 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[8] * (0.8832082235698083 - 0.26501644327144314 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[9] * (0.8132614702942372 - 0.31115926837054075 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[10] * (0.5672875904906922 - 0.23304233545561287 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[11] * (0.33340326645198737 - 0.1236136138824018 * applyconv_r);
                        temp_sample_r -= self.b_r[12]
                            * (0.20280263733605616 - 0.03531960962500105 * applyconv_r);
                        temp_sample_r -= self.b_r[13]
                            * (0.15864533788751345 + 0.00355160825317868 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[14] * (0.1254476748055512 + 0.019790104231765 * applyconv_r);
                        temp_sample_r -= self.b_r[15]
                            * (0.06666788902658917 + 0.00188830739903378 * applyconv_r);
                        temp_sample_r += self.b_r[16]
                            * (0.02977793355081072 + 0.02304216615605394 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[17] * (0.12821526330916558 + 0.026362383767778 * applyconv_r);
                        temp_sample_r += self.b_r[18]
                            * (0.19933812710210136 - 0.02932657234709721 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[19] * (0.18346460191225772 - 0.1285958195508063 * applyconv_r);
                        temp_sample_r -= self.b_r[20]
                            * (0.00088697526755385 + 0.15855257539277415 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[21] * (0.2890428671209676 + 0.06226286786982616 * applyconv_r);
                        temp_sample_r -= self.b_r[22]
                            * (0.49133546282552537 - 0.06512851581813534 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[23] * (0.5290801303076305 - 0.13606992188523465 * applyconv_r);
                        temp_sample_r -= self.b_r[24]
                            * (0.45897241332311706 - 0.15527194946346906 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[25] * (0.3553593862992435 - 0.1363477194170344 * applyconv_r);
                        temp_sample_r -= self.b_r[26]
                            * (0.26185269405237693 - 0.08736651482771546 * applyconv_r);
                        temp_sample_r -= self.b_r[27]
                            * (0.19997351944186473 - 0.01714565029656306 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[28] * (0.18894054145105646 + 0.0455761270574005 * applyconv_r);
                        temp_sample_r -= self.b_r[29]
                            * (0.24043993691153928 + 0.05267500387081067 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[30] * (0.2919185287382267 + 0.01922151122971644 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[31] * (0.2939978343058776 - 0.02238952856106585 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[32] * (0.2666221915529416 - 0.07760819463416335 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[33] * (0.2088120666712222 - 0.1193001735447964 * applyconv_r);
                        temp_sample_r -= self.b_r[34]
                            * (0.12916658879944876 - 0.11798638949823513 * applyconv_r);
                        temp_sample_r -= self.b_r[35]
                            * (0.07678815166012012 - 0.06826864734598684 * applyconv_r);
                        temp_sample_r -= self.b_r[36]
                            * (0.08568505484529348 - 0.00510459741104792 * applyconv_r);
                        temp_sample_r -= self.b_r[37]
                            * (0.13613615872486634 + 0.02288223583971244 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[38] * (0.17426657494209266 + 0.0272373722029644 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[39] * (0.1734361926100903 + 0.01412920547179825 * applyconv_r);
                        temp_sample_r -= self.b_r[40]
                            * (0.14548368977428555 - 0.02640418940455951 * applyconv_r);
                        temp_sample_r -= self.b_r[41]
                            * (0.10485295885802372 - 0.06334665781931498 * applyconv_r);
                        temp_sample_r -= self.b_r[42]
                            * (0.06632268974717079 - 0.05960343688612868 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[43] * (0.0691569203988204 - 0.03541337869596061 * applyconv_r);
                        temp_sample_r -= self.b_r[44]
                            * (0.11889611687783583 - 0.02250608307287119 * applyconv_r);
                        temp_sample_r -= self.b_r[45]
                            * (0.14598456370320673 + 0.00280345943128246 * applyconv_r);
                        temp_sample_r -= self.b_r[46]
                            * (0.12312084125613143 + 0.04947283933434576 * applyconv_r);
                        temp_sample_r -= self.b_r[47]
                            * (0.11379940289994711 + 0.06590080966570636 * applyconv_r);
                        temp_sample_r -= self.b_r[48]
                            * (0.12963290754003182 + 0.02597647654256477 * applyconv_r);
                        temp_sample_r -= self.b_r[49]
                            * (0.12723837402978638 - 0.04942071966927938 * applyconv_r);
                        temp_sample_r -= self.b_r[50]
                            * (0.09185015882996231 - 0.10420810015956679 * applyconv_r);
                        temp_sample_r -= self.b_r[51]
                            * (0.04011592913036545 - 0.10234174227772008 * applyconv_r);
                        temp_sample_r += self.b_r[52]
                            * (0.00992597785057113 + 0.05674042373836896 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[53] * (0.04921452178306781 - 0.0022269886711108 * applyconv_r);
                        temp_sample_r += self.b_r[54]
                            * (0.06096504883783566 - 0.04040426549982253 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[55] * (0.041135307187242 - 0.0419014359304996 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[56] * (0.0129269901765465 - 0.01121994018532499 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[57] * (0.0043712313243187 - 0.02482497612289103 * applyconv_r);
                        temp_sample_r -= self.b_r[58]
                            * (0.02090571264211918 - 0.03732746039260295 * applyconv_r);
                        temp_sample_r -= self.b_r[59]
                            * (0.04749751678612051 - 0.02960060937328099 * applyconv_r);
                        temp_sample_r -= self.b_r[60]
                            * (0.07675095194206227 - 0.02241927084099648 * applyconv_r);
                        temp_sample_r -= self.b_r[61]
                            * (0.08879414028581609 - 0.01144281133042115 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[62] * (0.0737885497499953 + 0.02518742701599147 * applyconv_r);
                        temp_sample_r -= self.b_r[63]
                            * (0.04677309194488959 + 0.08984657372223502 * applyconv_r);
                        temp_sample_r -= self.b_r[64]
                            * (0.02911874044176449 + 0.14202665940555093 * applyconv_r);
                        temp_sample_r -= self.b_r[65]
                            * (0.02103564720234969 + 0.14640411976171003 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[66] * (0.0194062642910194 + 0.10867274382865903 * applyconv_r);
                        temp_sample_r -= self.b_r[67]
                            * (0.03965401793931531 + 0.04775225375522835 * applyconv_r);
                        temp_sample_r -= self.b_r[68]
                            * (0.08102486457314527 - 0.03204447425666343 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[69] * (0.11794849372825778 - 0.1275566738269679 * applyconv_r);
                        temp_sample_r -= self.b_r[70]
                            * (0.11946469076758266 - 0.20151394599125422 * applyconv_r);
                        temp_sample_r -= self.b_r[71]
                            * (0.07404630324668053 - 0.21300634351769704 * applyconv_r);
                        temp_sample_r -= self.b_r[72]
                            * (0.00477584437144086 - 0.16864707684978708 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[73] * (0.0592482201437722 + 0.0939465144510945 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[74] * (0.1006098990745737 + 0.00419196431884887 * applyconv_r);
                        temp_sample_r += self.b_r[75]
                            * (0.10817907203844988 - 0.07459664480796091 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[76] * (0.08701102204768002 - 0.1112947743763056 * applyconv_r);
                        temp_sample_r += self.b_r[77]
                            * (0.05673785623180162 - 0.10638640242375266 * applyconv_r);
                        temp_sample_r += self.b_r[78]
                            * (0.02944190197442081 - 0.08499792583420167 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[79] * (0.01570145445652971 - 0.0619045684346532 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[80] * (0.02770233032476748 - 0.0457371313686548 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[81] * (0.0541716045917536 - 0.03965651064634598 * applyconv_r);
                        temp_sample_r += self.b_r[82]
                            * (0.06080831637644498 - 0.02909500789113911 * applyconv_r);
                    }
                    6 => {
                        temp_sample_l +=
                            self.b_l[1] * (1.3547203140549424 + 0.00220914099195157 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[2] * (1.63534207755253 - 0.11406232654509685 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[3] * (1.8233457569152587 - 0.42647194712964054 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[4] * (1.8615638623540587 - 0.7674418788758659 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[5] * (1.673327393388526 - 0.9516199732429301 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[6] * (1.2505413079489902 - 0.9841043351457286 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[7] * (0.7004912104728174 - 0.8737561211071899 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[8] * (0.1529179144808156 - 0.6119526602451905 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[9] * (0.37301992914152693 + 0.16755422915252094 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[10] * (0.7656853922849843 - 0.28554435228965386 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[11] * (0.9572656874993737 - 0.6165971916280605 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[12] * (1.0127355219391103 - 0.8182728840794395 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[13] * (0.9392010811723445 - 0.8007711186420587 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[14] * (0.7983189883295397 - 0.6581475033969441 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[15] * (0.6420008810045231 - 0.4613583300123262 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[16] * (0.4880730280282213 - 0.15506178974799034 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[17] * (0.3654517150194798 + 0.1612610376937672 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[18] * (0.31469581455759105 + 0.3225087003905395 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[19] * (0.368935348179458 + 0.25409418897237473 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[20] * (0.41092557722975687 + 0.131147304888783 * applyconv_l);
                        temp_sample_l -= self.b_l[21]
                            * (0.38584044480710594 + 0.06825323739722661 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[22] * (0.3337843400717867 + 0.04144255489164217 * applyconv_l);
                        temp_sample_l -= self.b_l[23]
                            * (0.26144203061699706 + 0.06031313105098152 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[24] * (0.258183420009205 + 0.03642289242586355 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[25] * (0.2809601849882266 + 0.00976973667327174 * applyconv_l);
                        temp_sample_l -= self.b_l[26]
                            * (0.25845682019095384 + 0.02749015358080831 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[27] * (0.26655607865953096 - 0.0032983967545569 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[28] * (0.3059008502693852 - 0.07375043215328811 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[29] * (0.328756839164709 - 0.12454134857516502 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[30] * (0.3816664318050656 - 0.1997391142860999 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[31] * (0.490681869372896 - 0.34785166842136384 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[32] * (0.6027475386762278 - 0.48685038872711034 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[33] * (0.6594467862709064 - 0.4984465788597552 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[34] * (0.6448895580871729 - 0.4051440649980699 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[35] * (0.5581873035343435 - 0.28029870614987346 * applyconv_l);
                        temp_sample_l -= self.b_l[36]
                            * (0.43110859113387556 - 0.15373504582939335 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[37] * (0.3772689496609627 - 0.11570983506028532 * applyconv_l);
                        temp_sample_l -= self.b_l[38]
                            * (0.39953242355200935 - 0.17879231130484088 * applyconv_l);
                        temp_sample_l -= self.b_l[39]
                            * (0.36726676379100875 - 0.22013553023983223 * applyconv_l);
                        temp_sample_l -= self.b_l[40]
                            * (0.27187029469227386 - 0.18461171768478427 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[41] * (0.21109334552321635 - 0.1449748131808357 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[42] * (0.19808797405293213 - 0.1491657992818694 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[43] * (0.1628792678549567 - 0.15146098461120627 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[44] * (0.1108662147716336 - 0.13182973443924018 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[45] * (0.0753104323689056 - 0.08062172796472888 * applyconv_l);
                        temp_sample_l -= self.b_l[46]
                            * (0.01747364473230771 + 0.02201865873632456 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[47] * (0.03080279125662693 - 0.087217562409721 * applyconv_l);
                        temp_sample_l += self.b_l[48]
                            * (0.02354148659185142 - 0.06376361763053796 * applyconv_l);
                        temp_sample_l -= self.b_l[49]
                            * (0.02835772372098715 + 0.00589978513642627 * applyconv_l);
                        temp_sample_l -= self.b_l[50]
                            * (0.08983370744565244 - 0.02350960427706536 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[51] * (0.1414894762005538 - 0.03329826628693369 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[52] * (0.1757650267457258 - 0.0650754665124188 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[53] * (0.1716886566657386 - 0.07734801128437317 * applyconv_l);
                        temp_sample_l -= self.b_l[54]
                            * (0.14107027738292105 - 0.03136459344220402 * applyconv_l);
                        temp_sample_l -= self.b_l[55]
                            * (0.12287163395380074 + 0.01933408169185258 * applyconv_l);
                        temp_sample_l -= self.b_l[56]
                            * (0.12276622398112971 + 0.01983508766241737 * applyconv_l);
                        temp_sample_l -= self.b_l[57]
                            * (0.12349721440213673 - 0.01111031415304768 * applyconv_l);
                        temp_sample_l -= self.b_l[58]
                            * (0.08649454142716655 + 0.02252815645513927 * applyconv_l);
                        temp_sample_l -= self.b_l[59]
                            * (0.00953083685474757 + 0.13778878548343007 * applyconv_l);
                        temp_sample_l += self.b_l[60]
                            * (0.06045983158868478 - 0.23966318224935096 * applyconv_l);
                        temp_sample_l += self.b_l[61]
                            * (0.09053229817093242 - 0.27190119941572544 * applyconv_l);
                        temp_sample_l += self.b_l[62]
                            * (0.08112662178843048 - 0.22456862606452327 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[63] * (0.0750352568624373 - 0.14330154410548213 * applyconv_l);
                        temp_sample_l += self.b_l[64]
                            * (0.07372595404399729 - 0.06185193766408734 * applyconv_l);
                        temp_sample_l += self.b_l[65]
                            * (0.06073789200080433 + 0.01261857435786178 * applyconv_l);
                        temp_sample_l += self.b_l[66]
                            * (0.04616712695742254 + 0.05851771967084609 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[67] * (0.010362355103459 + 0.08286534414423796 * applyconv_l);
                        temp_sample_l -= self.b_l[68]
                            * (0.03708389413229191 - 0.06695282381039531 * applyconv_l);
                        temp_sample_l -= self.b_l[69]
                            * (0.07092204876981217 - 0.01915829199112784 * applyconv_l);
                        temp_sample_l -= self.b_l[70]
                            * (0.09443579589460312 + 0.01210082455316246 * applyconv_l);
                        temp_sample_l -= self.b_l[71]
                            * (0.07824038577769601 + 0.06121988546065113 * applyconv_l);
                        temp_sample_l -= self.b_l[72]
                            * (0.00854730633079399 + 0.14468518752295506 * applyconv_l);
                        temp_sample_l += self.b_l[73]
                            * (0.06845589924191028 - 0.18902431382592944 * applyconv_l);
                        temp_sample_l += self.b_l[74]
                            * (0.10351569998375465 - 0.13204443060279647 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[75] * (0.1051336875853218 - 0.02993199294485649 * applyconv_l);
                        temp_sample_l += self.b_l[76]
                            * (0.08896978950235003 + 0.04074499273825906 * applyconv_l);
                        temp_sample_l +=
                            self.b_l[77] * (0.0369753773405098 + 0.09217751130846838 * applyconv_l);
                        temp_sample_l -= self.b_l[78]
                            * (0.04014322441280276 - 0.14062297149365666 * applyconv_l);
                        temp_sample_l -= self.b_l[79]
                            * (0.10505934581398618 - 0.16988861157275814 * applyconv_l);
                        temp_sample_l -= self.b_l[80]
                            * (0.13937661651676272 - 0.15083294570551492 * applyconv_l);
                        temp_sample_l -=
                            self.b_l[81] * (0.1318345884510844 - 0.06657454442471208 * applyconv_l);
                        temp_sample_r +=
                            self.b_r[1] * (1.3547203140549424 + 0.00220914099195157 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[2] * (1.63534207755253 - 0.11406232654509685 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[3] * (1.8233457569152587 - 0.42647194712964054 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[4] * (1.8615638623540587 - 0.7674418788758659 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[5] * (1.673327393388526 - 0.9516199732429301 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[6] * (1.2505413079489902 - 0.9841043351457286 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[7] * (0.7004912104728174 - 0.8737561211071899 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[8] * (0.1529179144808156 - 0.6119526602451905 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[9] * (0.37301992914152693 + 0.16755422915252094 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[10] * (0.7656853922849843 - 0.28554435228965386 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[11] * (0.9572656874993737 - 0.6165971916280605 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[12] * (1.0127355219391103 - 0.8182728840794395 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[13] * (0.9392010811723445 - 0.8007711186420587 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[14] * (0.7983189883295397 - 0.6581475033969441 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[15] * (0.6420008810045231 - 0.4613583300123262 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[16] * (0.4880730280282213 - 0.15506178974799034 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[17] * (0.3654517150194798 + 0.1612610376937672 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[18] * (0.31469581455759105 + 0.3225087003905395 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[19] * (0.368935348179458 + 0.25409418897237473 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[20] * (0.41092557722975687 + 0.131147304888783 * applyconv_r);
                        temp_sample_r -= self.b_r[21]
                            * (0.38584044480710594 + 0.06825323739722661 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[22] * (0.3337843400717867 + 0.04144255489164217 * applyconv_r);
                        temp_sample_r -= self.b_r[23]
                            * (0.26144203061699706 + 0.06031313105098152 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[24] * (0.258183420009205 + 0.03642289242586355 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[25] * (0.2809601849882266 + 0.00976973667327174 * applyconv_r);
                        temp_sample_r -= self.b_r[26]
                            * (0.25845682019095384 + 0.02749015358080831 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[27] * (0.26655607865953096 - 0.0032983967545569 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[28] * (0.3059008502693852 - 0.07375043215328811 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[29] * (0.328756839164709 - 0.12454134857516502 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[30] * (0.3816664318050656 - 0.1997391142860999 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[31] * (0.490681869372896 - 0.34785166842136384 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[32] * (0.6027475386762278 - 0.48685038872711034 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[33] * (0.6594467862709064 - 0.4984465788597552 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[34] * (0.6448895580871729 - 0.4051440649980699 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[35] * (0.5581873035343435 - 0.28029870614987346 * applyconv_r);
                        temp_sample_r -= self.b_r[36]
                            * (0.43110859113387556 - 0.15373504582939335 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[37] * (0.3772689496609627 - 0.11570983506028532 * applyconv_r);
                        temp_sample_r -= self.b_r[38]
                            * (0.39953242355200935 - 0.17879231130484088 * applyconv_r);
                        temp_sample_r -= self.b_r[39]
                            * (0.36726676379100875 - 0.22013553023983223 * applyconv_r);
                        temp_sample_r -= self.b_r[40]
                            * (0.27187029469227386 - 0.18461171768478427 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[41] * (0.21109334552321635 - 0.1449748131808357 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[42] * (0.19808797405293213 - 0.1491657992818694 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[43] * (0.1628792678549567 - 0.15146098461120627 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[44] * (0.1108662147716336 - 0.13182973443924018 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[45] * (0.0753104323689056 - 0.08062172796472888 * applyconv_r);
                        temp_sample_r -= self.b_r[46]
                            * (0.01747364473230771 + 0.02201865873632456 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[47] * (0.03080279125662693 - 0.087217562409721 * applyconv_r);
                        temp_sample_r += self.b_r[48]
                            * (0.02354148659185142 - 0.06376361763053796 * applyconv_r);
                        temp_sample_r -= self.b_r[49]
                            * (0.02835772372098715 + 0.00589978513642627 * applyconv_r);
                        temp_sample_r -= self.b_r[50]
                            * (0.08983370744565244 - 0.02350960427706536 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[51] * (0.1414894762005538 - 0.03329826628693369 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[52] * (0.1757650267457258 - 0.0650754665124188 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[53] * (0.1716886566657386 - 0.07734801128437317 * applyconv_r);
                        temp_sample_r -= self.b_r[54]
                            * (0.14107027738292105 - 0.03136459344220402 * applyconv_r);
                        temp_sample_r -= self.b_r[55]
                            * (0.12287163395380074 + 0.01933408169185258 * applyconv_r);
                        temp_sample_r -= self.b_r[56]
                            * (0.12276622398112971 + 0.01983508766241737 * applyconv_r);
                        temp_sample_r -= self.b_r[57]
                            * (0.12349721440213673 - 0.01111031415304768 * applyconv_r);
                        temp_sample_r -= self.b_r[58]
                            * (0.08649454142716655 + 0.02252815645513927 * applyconv_r);
                        temp_sample_r -= self.b_r[59]
                            * (0.00953083685474757 + 0.13778878548343007 * applyconv_r);
                        temp_sample_r += self.b_r[60]
                            * (0.06045983158868478 - 0.23966318224935096 * applyconv_r);
                        temp_sample_r += self.b_r[61]
                            * (0.09053229817093242 - 0.27190119941572544 * applyconv_r);
                        temp_sample_r += self.b_r[62]
                            * (0.08112662178843048 - 0.22456862606452327 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[63] * (0.0750352568624373 - 0.14330154410548213 * applyconv_r);
                        temp_sample_r += self.b_r[64]
                            * (0.07372595404399729 - 0.06185193766408734 * applyconv_r);
                        temp_sample_r += self.b_r[65]
                            * (0.06073789200080433 + 0.01261857435786178 * applyconv_r);
                        temp_sample_r += self.b_r[66]
                            * (0.04616712695742254 + 0.05851771967084609 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[67] * (0.010362355103459 + 0.08286534414423796 * applyconv_r);
                        temp_sample_r -= self.b_r[68]
                            * (0.03708389413229191 - 0.06695282381039531 * applyconv_r);
                        temp_sample_r -= self.b_r[69]
                            * (0.07092204876981217 - 0.01915829199112784 * applyconv_r);
                        temp_sample_r -= self.b_r[70]
                            * (0.09443579589460312 + 0.01210082455316246 * applyconv_r);
                        temp_sample_r -= self.b_r[71]
                            * (0.07824038577769601 + 0.06121988546065113 * applyconv_r);
                        temp_sample_r -= self.b_r[72]
                            * (0.00854730633079399 + 0.14468518752295506 * applyconv_r);
                        temp_sample_r += self.b_r[73]
                            * (0.06845589924191028 - 0.18902431382592944 * applyconv_r);
                        temp_sample_r += self.b_r[74]
                            * (0.10351569998375465 - 0.13204443060279647 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[75] * (0.1051336875853218 - 0.02993199294485649 * applyconv_r);
                        temp_sample_r += self.b_r[76]
                            * (0.08896978950235003 + 0.04074499273825906 * applyconv_r);
                        temp_sample_r +=
                            self.b_r[77] * (0.0369753773405098 + 0.09217751130846838 * applyconv_r);
                        temp_sample_r -= self.b_r[78]
                            * (0.04014322441280276 - 0.14062297149365666 * applyconv_r);
                        temp_sample_r -= self.b_r[79]
                            * (0.10505934581398618 - 0.16988861157275814 * applyconv_r);
                        temp_sample_r -= self.b_r[80]
                            * (0.13937661651676272 - 0.15083294570551492 * applyconv_r);
                        temp_sample_r -=
                            self.b_r[81] * (0.1318345884510844 - 0.06657454442471208 * applyconv_r);
                    }
                    _ => {}
                }
                input_sample_l *= correctdrygain;
                input_sample_l += temp_sample_l * color_intensity;
                input_sample_l /= correctboost;
                ata_halfway_sample_l += input_sample_l;
                input_sample_r *= correctdrygain;
                input_sample_r += temp_sample_r * color_intensity;
                input_sample_r /= correctboost;
                ata_halfway_sample_r += input_sample_r;
                clamp = input_sample_l - self.last_post_sample_l;
                if clamp > threshold {
                    input_sample_l = self.last_post_sample_l + threshold;
                }
                if -clamp > rarefaction {
                    input_sample_l = self.last_post_sample_l - rarefaction;
                }
                self.last_post_sample_l = input_sample_l;
                clamp = input_sample_r - self.last_post_sample_r;
                if clamp > threshold {
                    input_sample_r = self.last_post_sample_r + threshold;
                }
                if -clamp > rarefaction {
                    input_sample_r = self.last_post_sample_r - rarefaction;
                }
                self.last_post_sample_r = input_sample_r;
                clamp = ata_halfway_sample_l - self.last_post_half_sample_l;
                if clamp > threshold {
                    ata_halfway_sample_l = self.last_post_half_sample_l + threshold;
                }
                if -clamp > rarefaction {
                    ata_halfway_sample_l = self.last_post_half_sample_l - rarefaction;
                }
                self.last_post_half_sample_l = ata_halfway_sample_l;
                clamp = ata_halfway_sample_r - self.last_post_half_sample_r;
                if clamp > threshold {
                    ata_halfway_sample_r = self.last_post_half_sample_r + threshold;
                }
                if -clamp > rarefaction {
                    ata_halfway_sample_r = self.last_post_half_sample_r - rarefaction;
                }
                self.last_post_half_sample_r = ata_halfway_sample_r;
                let mut head_bump_l: f64;
                let mut head_bump_r: f64;
                if self.flip {
                    self.iir_head_bump_al += input_sample_l * head_bump_freq;
                    self.iir_head_bump_al -= self.iir_head_bump_al
                        * self.iir_head_bump_al
                        * self.iir_head_bump_al
                        * head_bump_freq;
                    if self.iir_head_bump_al > 0.0 {
                        self.iir_head_bump_al -= dcblock;
                    }
                    if self.iir_head_bump_al < 0.0 {
                        self.iir_head_bump_al += dcblock;
                    }
                    if f64::abs(self.iir_head_bump_al) > 100.0 {
                        self.iir_head_bump_al = 0.0;
                        self.iir_head_bump_bl = 0.0;
                        self.iir_half_head_bump_al = 0.0;
                        self.iir_half_head_bump_bl = 0.0;
                    }
                    head_bump_l = self.iir_head_bump_al;
                    self.iir_head_bump_ar += input_sample_r * head_bump_freq;
                    self.iir_head_bump_ar -= self.iir_head_bump_ar
                        * self.iir_head_bump_ar
                        * self.iir_head_bump_ar
                        * head_bump_freq;
                    if self.iir_head_bump_ar > 0.0 {
                        self.iir_head_bump_ar -= dcblock;
                    }
                    if self.iir_head_bump_ar < 0.0 {
                        self.iir_head_bump_ar += dcblock;
                    }
                    if f64::abs(self.iir_head_bump_ar) > 100.0 {
                        self.iir_head_bump_ar = 0.0;
                        self.iir_head_bump_br = 0.0;
                        self.iir_half_head_bump_ar = 0.0;
                        self.iir_half_head_bump_br = 0.0;
                    }
                    head_bump_r = self.iir_head_bump_ar;
                } else {
                    self.iir_head_bump_bl += input_sample_l * head_bump_freq;
                    self.iir_head_bump_bl -= self.iir_head_bump_bl
                        * self.iir_head_bump_bl
                        * self.iir_head_bump_bl
                        * head_bump_freq;
                    if self.iir_head_bump_bl > 0.0 {
                        self.iir_head_bump_bl -= dcblock;
                    }
                    if self.iir_head_bump_bl < 0.0 {
                        self.iir_head_bump_bl += dcblock;
                    }
                    if f64::abs(self.iir_head_bump_bl) > 100.0 {
                        self.iir_head_bump_al = 0.0;
                        self.iir_head_bump_bl = 0.0;
                        self.iir_half_head_bump_al = 0.0;
                        self.iir_half_head_bump_bl = 0.0;
                    }
                    head_bump_l = self.iir_head_bump_bl;
                    self.iir_head_bump_br += input_sample_r * head_bump_freq;
                    self.iir_head_bump_br -= self.iir_head_bump_br
                        * self.iir_head_bump_br
                        * self.iir_head_bump_br
                        * head_bump_freq;
                    if self.iir_head_bump_br > 0.0 {
                        self.iir_head_bump_br -= dcblock;
                    }
                    if self.iir_head_bump_br < 0.0 {
                        self.iir_head_bump_br += dcblock;
                    }
                    if f64::abs(self.iir_head_bump_br) > 100.0 {
                        self.iir_head_bump_ar = 0.0;
                        self.iir_head_bump_br = 0.0;
                        self.iir_half_head_bump_ar = 0.0;
                        self.iir_half_head_bump_br = 0.0;
                    }
                    head_bump_r = self.iir_head_bump_br;
                }
                head_bump_l /= lows_pad;
                input_sample_l = input_sample_l * (1.0 - heavy) + head_bump_l * heavy;
                head_bump_r /= lows_pad;
                input_sample_r = input_sample_r * (1.0 - heavy) + head_bump_r * heavy;
                if self.flip {
                    self.iir_half_head_bump_al += ata_halfway_sample_l * head_bump_freq;
                    self.iir_half_head_bump_al -= self.iir_half_head_bump_al
                        * self.iir_half_head_bump_al
                        * self.iir_half_head_bump_al
                        * head_bump_freq;
                    if self.iir_half_head_bump_al > 0.0 {
                        self.iir_half_head_bump_al -= dcblock;
                    }
                    if self.iir_half_head_bump_al < 0.0 {
                        self.iir_half_head_bump_al += dcblock;
                    }
                    if f64::abs(self.iir_half_head_bump_al) > 100.0 {
                        self.iir_head_bump_al = 0.0;
                        self.iir_head_bump_bl = 0.0;
                        self.iir_half_head_bump_al = 0.0;
                        self.iir_half_head_bump_bl = 0.0;
                    }
                    head_bump_l = self.iir_half_head_bump_al;
                    self.iir_half_head_bump_ar += ata_halfway_sample_r * head_bump_freq;
                    self.iir_half_head_bump_ar -= self.iir_half_head_bump_ar
                        * self.iir_half_head_bump_ar
                        * self.iir_half_head_bump_ar
                        * head_bump_freq;
                    if self.iir_half_head_bump_ar > 0.0 {
                        self.iir_half_head_bump_ar -= dcblock;
                    }
                    if self.iir_half_head_bump_ar < 0.0 {
                        self.iir_half_head_bump_ar += dcblock;
                    }
                    if f64::abs(self.iir_half_head_bump_ar) > 100.0 {
                        self.iir_head_bump_ar = 0.0;
                        self.iir_head_bump_br = 0.0;
                        self.iir_half_head_bump_ar = 0.0;
                        self.iir_half_head_bump_br = 0.0;
                    }
                    head_bump_r = self.iir_half_head_bump_ar;
                } else {
                    self.iir_half_head_bump_bl += ata_halfway_sample_l * head_bump_freq;
                    self.iir_half_head_bump_bl -= self.iir_half_head_bump_bl
                        * self.iir_half_head_bump_bl
                        * self.iir_half_head_bump_bl
                        * head_bump_freq;
                    if self.iir_half_head_bump_bl > 0.0 {
                        self.iir_half_head_bump_bl -= dcblock;
                    }
                    if self.iir_half_head_bump_bl < 0.0 {
                        self.iir_half_head_bump_bl += dcblock;
                    }
                    if f64::abs(self.iir_half_head_bump_bl) > 100.0 {
                        self.iir_head_bump_al = 0.0;
                        self.iir_head_bump_bl = 0.0;
                        self.iir_half_head_bump_al = 0.0;
                        self.iir_half_head_bump_bl = 0.0;
                    }
                    head_bump_l = self.iir_half_head_bump_bl;
                    self.iir_half_head_bump_br += ata_halfway_sample_r * head_bump_freq;
                    self.iir_half_head_bump_br -= self.iir_half_head_bump_br
                        * self.iir_half_head_bump_br
                        * self.iir_half_head_bump_br
                        * head_bump_freq;
                    if self.iir_half_head_bump_br > 0.0 {
                        self.iir_half_head_bump_br -= dcblock;
                    }
                    if self.iir_half_head_bump_br < 0.0 {
                        self.iir_half_head_bump_br += dcblock;
                    }
                    if f64::abs(self.iir_half_head_bump_br) > 100.0 {
                        self.iir_head_bump_ar = 0.0;
                        self.iir_head_bump_br = 0.0;
                        self.iir_half_head_bump_ar = 0.0;
                        self.iir_half_head_bump_br = 0.0;
                    }
                    head_bump_r = self.iir_half_head_bump_br;
                }
                head_bump_l /= lows_pad;
                ata_halfway_sample_l = ata_halfway_sample_l * (1.0 - heavy) + head_bump_l * heavy;
                head_bump_r /= lows_pad;
                ata_halfway_sample_r = ata_halfway_sample_r * (1.0 - heavy) + head_bump_r * heavy;
                self.ata_cl = ata_halfway_sample_l - ata_half_dry_sample_l;
                if self.flip {
                    self.ata_al *= 0.94;
                    self.ata_bl *= 0.94;
                    self.ata_al += self.ata_cl;
                    self.ata_bl -= self.ata_cl;
                    self.ata_cl = self.ata_al;
                } else {
                    self.ata_bl *= 0.94;
                    self.ata_al *= 0.94;
                    self.ata_bl += self.ata_cl;
                    self.ata_al -= self.ata_cl;
                    self.ata_cl = self.ata_bl;
                }
                self.ata_half_diff_sample_l = self.ata_cl * 0.94;
                self.ata_cr = ata_halfway_sample_r - ata_half_dry_sample_r;
                if self.flip {
                    self.ata_ar *= 0.94;
                    self.ata_br *= 0.94;
                    self.ata_ar += self.ata_cr;
                    self.ata_br -= self.ata_cr;
                    self.ata_cr = self.ata_ar;
                } else {
                    self.ata_br *= 0.94;
                    self.ata_ar *= 0.94;
                    self.ata_br += self.ata_cr;
                    self.ata_ar -= self.ata_cr;
                    self.ata_cr = self.ata_br;
                }
                self.ata_half_diff_sample_r = self.ata_cr * 0.94;
                self.ata_cl = input_sample_l - ata_dry_sample_l;
                if self.flip {
                    self.ata_al *= 0.94;
                    self.ata_bl *= 0.94;
                    self.ata_al += self.ata_cl;
                    self.ata_bl -= self.ata_cl;
                    self.ata_cl = self.ata_al;
                } else {
                    self.ata_bl *= 0.94;
                    self.ata_al *= 0.94;
                    self.ata_bl += self.ata_cl;
                    self.ata_al -= self.ata_cl;
                    self.ata_cl = self.ata_bl;
                }
                self.ata_diff_sample_l = self.ata_cl * 0.94;
                self.ata_cr = input_sample_r - ata_dry_sample_r;
                if self.flip {
                    self.ata_ar *= 0.94;
                    self.ata_br *= 0.94;
                    self.ata_ar += self.ata_cr;
                    self.ata_br -= self.ata_cr;
                    self.ata_cr = self.ata_ar;
                } else {
                    self.ata_br *= 0.94;
                    self.ata_ar *= 0.94;
                    self.ata_br += self.ata_cr;
                    self.ata_ar -= self.ata_cr;
                    self.ata_cr = self.ata_br;
                }
                self.ata_diff_sample_r = self.ata_cr * 0.94;
                self.flip = !self.flip;
                input_sample_l = ata_dry_sample_l;
                input_sample_l += (self.ata_diff_sample_l
                    + self.ata_half_diff_sample_l
                    + self.ata_prev_diff_sample_l)
                    / 1.0;
                self.ata_prev_diff_sample_l = self.ata_diff_sample_l / 2.0;
                input_sample_r = ata_dry_sample_r;
                input_sample_r += (self.ata_diff_sample_r
                    + self.ata_half_diff_sample_r
                    + self.ata_prev_diff_sample_r)
                    / 1.0;
                self.ata_prev_diff_sample_r = self.ata_diff_sample_r / 2.0;
                clamp = input_sample_l - self.post_post_sample_l;
                if clamp > post_threshold {
                    input_sample_l = self.post_post_sample_l + post_threshold;
                }
                if -clamp > post_rarefaction {
                    input_sample_l = self.post_post_sample_l - post_rarefaction;
                }
                self.post_post_sample_l = input_sample_l;
                input_sample_l /= post_trim;
                input_sample_l *= output;
                clamp = input_sample_r - self.post_post_sample_r;
                if clamp > post_threshold {
                    input_sample_r = self.post_post_sample_r + post_threshold;
                }
                if -clamp > post_rarefaction {
                    input_sample_r = self.post_post_sample_r - post_rarefaction;
                }
                self.post_post_sample_r = input_sample_r;
                input_sample_r /= post_trim;
                input_sample_r *= output;
                if cycle_end == 4 {
                    self.last_ref_l[0] = self.last_ref_l[4];
                    self.last_ref_l[2] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[1] = (self.last_ref_l[0] + self.last_ref_l[2]) / 2.0;
                    self.last_ref_l[3] = (self.last_ref_l[2] + input_sample_l) / 2.0;
                    self.last_ref_l[4] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[4];
                    self.last_ref_r[2] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[1] = (self.last_ref_r[0] + self.last_ref_r[2]) / 2.0;
                    self.last_ref_r[3] = (self.last_ref_r[2] + input_sample_r) / 2.0;
                    self.last_ref_r[4] = input_sample_r;
                }
                if cycle_end == 3 {
                    self.last_ref_l[0] = self.last_ref_l[3];
                    self.last_ref_l[2] =
                        (self.last_ref_l[0] + self.last_ref_l[0] + input_sample_l) / 3.0;
                    self.last_ref_l[1] =
                        (self.last_ref_l[0] + input_sample_l + input_sample_l) / 3.0;
                    self.last_ref_l[3] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[3];
                    self.last_ref_r[2] =
                        (self.last_ref_r[0] + self.last_ref_r[0] + input_sample_r) / 3.0;
                    self.last_ref_r[1] =
                        (self.last_ref_r[0] + input_sample_r + input_sample_r) / 3.0;
                    self.last_ref_r[3] = input_sample_r;
                }
                if cycle_end == 2 {
                    self.last_ref_l[0] = self.last_ref_l[2];
                    self.last_ref_l[1] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[2] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[2];
                    self.last_ref_r[1] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[2] = input_sample_r;
                }
                if cycle_end == 1 {
                    self.last_ref_l[0] = input_sample_l;
                    self.last_ref_r[0] = input_sample_r;
                }
                self.cycle = 0;
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            } else {
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
