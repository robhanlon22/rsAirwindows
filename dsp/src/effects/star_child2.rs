//! StarChild2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StarChild2",
    "rsstas",
    &[
        Parameter::new("Sustain", 1.0),
        Parameter::new("Grain", 0.7),
        Parameter::new("Dry/Wet", 0.2),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    last_ref_l: [f64; 7],
    last_ref_r: [f64; 7],
    cycle: i32,
    d: Box<[f64]>,
    d_count: i32,
    p: Box<[i32]>,
    t: Box<[i32]>,
    out_l: Box<[f64]>,
    out_r: Box<[f64]>,
    pitch_counter: i32,
    increment: i32,
    duty_cycle: i32,
    wear_l: [f64; 11],
    wear_r: [f64; 11],
    factor: [f64; 11],
    wear_l_prev: f64,
    wear_r_prev: f64,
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
            last_ref_l: [0.0; 7],
            last_ref_r: [0.0; 7],
            cycle: 0,
            d: crate::buffer(old.as_deref_mut().map(|s| &mut s.d), 0.0, 45102),
            d_count: 0,
            p: crate::buffer(old.as_deref_mut().map(|s| &mut s.p), 0, 171),
            t: crate::buffer(old.as_deref_mut().map(|s| &mut s.t), 0, 171),
            out_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.out_l), 0.0, 171),
            out_r: crate::buffer(old.map(|s| &mut s.out_r), 0.0, 171),
            pitch_counter: 2,
            increment: 1,
            duty_cycle: 1,
            wear_l: [0.0; 11],
            wear_r: [0.0; 11],
            factor: [0.0; 11],
            wear_l_prev: 0.0,
            wear_r_prev: 0.0,
        };
        let mut count: i32;
        {
            count = 0;
            while count < 6 {
                state.last_ref_l[count as usize] = 0.0;
                state.last_ref_r[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 44101 {
                state.d[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 11 {
                state.wear_l[count as usize] = 0.0;
                state.wear_r[count as usize] = 0.0;
                state.factor[count as usize] = 0.0;
                count += 1;
            }
        }
        state.p[0] = 1;
        state.p[1] = 11;
        state.p[2] = 13;
        state.p[3] = 17;
        state.p[4] = 19;
        state.p[5] = 23;
        state.p[6] = 29;
        state.p[7] = 31;
        state.p[8] = 37;
        state.p[9] = 41;
        state.p[10] = 43;
        state.p[11] = 47;
        state.p[12] = 53;
        state.p[13] = 59;
        state.p[14] = 61;
        state.p[15] = 67;
        state.p[16] = 71;
        state.p[17] = 73;
        state.p[18] = 79;
        state.p[19] = 83;
        state.p[20] = 89;
        state.p[21] = 97;
        state.p[22] = 101;
        state.p[23] = 103;
        state.p[24] = 107;
        state.p[25] = 109;
        state.p[26] = 113;
        state.p[27] = 127;
        state.p[28] = 131;
        state.p[29] = 137;
        state.p[30] = 139;
        state.p[31] = 149;
        state.p[32] = 151;
        state.p[33] = 157;
        state.p[34] = 163;
        state.p[35] = 167;
        state.p[36] = 173;
        state.p[37] = 179;
        state.p[38] = 181;
        state.p[39] = 191;
        state.p[40] = 193;
        state.p[41] = 197;
        state.p[42] = 199;
        state.p[43] = 211;
        state.p[44] = 223;
        state.p[45] = 227;
        state.p[46] = 229;
        state.p[47] = 233;
        state.p[48] = 239;
        state.p[49] = 241;
        state.p[50] = 251;
        state.p[51] = 257;
        state.p[52] = 263;
        state.p[53] = 269;
        state.p[54] = 271;
        state.p[55] = 277;
        state.p[56] = 281;
        state.p[57] = 283;
        state.p[58] = 293;
        state.p[59] = 307;
        state.p[60] = 311;
        state.p[61] = 313;
        state.p[62] = 317;
        state.p[63] = 331;
        state.p[64] = 337;
        state.p[65] = 347;
        state.p[66] = 349;
        state.p[67] = 353;
        state.p[68] = 359;
        state.p[69] = 367;
        state.p[70] = 373;
        state.p[71] = 379;
        state.p[72] = 383;
        state.p[73] = 389;
        state.p[74] = 397;
        state.p[75] = 401;
        state.p[76] = 409;
        state.p[77] = 419;
        state.p[78] = 421;
        state.p[79] = 431;
        state.p[80] = 433;
        state.p[81] = 439;
        state.p[82] = 443;
        state.p[83] = 449;
        state.p[84] = 457;
        state.p[85] = 461;
        state.p[86] = 463;
        state.p[87] = 467;
        state.p[88] = 479;
        state.p[89] = 487;
        state.p[90] = 491;
        state.p[91] = 499;
        state.p[92] = 503;
        state.p[93] = 509;
        state.p[94] = 521;
        state.p[95] = 523;
        state.p[96] = 541;
        state.p[97] = 547;
        state.p[98] = 557;
        state.p[99] = 563;
        state.p[100] = 569;
        state.p[101] = 571;
        state.p[102] = 577;
        state.p[103] = 587;
        state.p[104] = 593;
        state.p[105] = 599;
        state.p[106] = 601;
        state.p[107] = 607;
        state.p[108] = 613;
        state.p[109] = 617;
        state.p[110] = 619;
        state.p[111] = 631;
        state.p[112] = 641;
        state.p[113] = 643;
        state.p[114] = 647;
        state.p[115] = 653;
        state.p[116] = 659;
        state.p[117] = 661;
        state.p[118] = 673;
        state.p[119] = 677;
        state.p[120] = 683;
        state.p[121] = 691;
        state.p[122] = 701;
        state.p[123] = 709;
        state.p[124] = 719;
        state.p[125] = 727;
        state.p[126] = 733;
        state.p[127] = 739;
        state.p[128] = 743;
        state.p[129] = 751;
        state.p[130] = 757;
        state.p[131] = 761;
        state.p[132] = 769;
        state.p[133] = 773;
        state.p[134] = 787;
        state.p[135] = 797;
        state.p[136] = 809;
        state.p[137] = 811;
        state.p[138] = 821;
        state.p[139] = 823;
        state.p[140] = 827;
        state.p[141] = 829;
        state.p[142] = 839;
        state.p[143] = 853;
        state.p[144] = 857;
        state.p[145] = 859;
        state.p[146] = 863;
        state.p[147] = 877;
        state.p[148] = 881;
        state.p[149] = 883;
        state.p[150] = 887;
        state.p[151] = 907;
        state.p[152] = 911;
        state.p[153] = 919;
        state.p[154] = 929;
        state.p[155] = 937;
        state.p[156] = 941;
        state.p[157] = 947;
        state.p[158] = 953;
        state.p[159] = 967;
        state.p[160] = 971;
        state.p[161] = 977;
        state.p[162] = 983;
        state.p[163] = 991;
        state.p[164] = 997;
        state.p[165] = 998;
        state.p[166] = 999;
        let mut assign: i32;
        {
            count = 0;
            while count < 165 {
                state.t[count as usize] = state.p[count as usize];
                assign = state.p[count as usize] % 10;
                match assign {
                    1 => {
                        state.out_l[count as usize] = 0.0;
                        state.out_r[count as usize] = f64::from(state.p[count as usize]);
                    }
                    3 => {
                        state.out_l[count as usize] = f64::from(state.p[count as usize]) * 0.25;
                        state.out_r[count as usize] = f64::from(state.p[count as usize]) * 0.75;
                    }
                    7 => {
                        state.out_l[count as usize] = f64::from(state.p[count as usize]) * 0.75;
                        state.out_r[count as usize] = f64::from(state.p[count as usize]) * 0.25;
                    }
                    9 => {
                        state.out_l[count as usize] = f64::from(state.p[count as usize]);
                        state.out_r[count as usize] = 0.0;
                    }
                    _ => {}
                }
                count += 1;
            }
        }
        state
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_sustain, control_grain, control_dry_wet] = params;
        let mut overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let mut buffer_l: i32;
        let mut buffer_r: i32;
        let range_direct: i32 = (f64::powf(f64::from(control_grain), 2.0) * 156.0 + 7.0) as i32;
        let scale_direct: f32 = (f64::powf(f64::from(control_sustain), 2.0)
            * (3280.0 / f64::from(range_direct))
            + 2.0) as f32;
        let output_pad: f32 = (f64::from(i32::wrapping_mul(4, range_direct))
            * f64::sqrt(f64::from(range_direct))) as f32;
        overallscale = (1.0 - f64::from(control_grain)) * 9.0 + 1.0;
        let mut gain: f32 = overallscale as f32;
        if f64::from(gain) > 1.0 {
            self.factor[0] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[0] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[1] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[1] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[2] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[2] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[3] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[3] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[4] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[4] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[5] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[5] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[6] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[6] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[7] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[7] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[8] = 1.0;
            gain = (f64::from(gain) - (1.0)) as f32;
        } else {
            self.factor[8] = f64::from(gain);
            gain = 0.0f32;
        }
        if f64::from(gain) > 1.0 {
            self.factor[9] = 1.0;
        } else {
            self.factor[9] = f64::from(gain);
        }
        if overallscale < 1.0 {
            overallscale = 1.0;
        }
        self.factor[0] /= overallscale;
        self.factor[1] /= overallscale;
        self.factor[2] /= overallscale;
        self.factor[3] /= overallscale;
        self.factor[4] /= overallscale;
        self.factor[5] /= overallscale;
        self.factor[6] /= overallscale;
        self.factor[7] /= overallscale;
        self.factor[8] /= overallscale;
        self.factor[9] /= overallscale;
        let mut accumulator_sample: f32;
        let mut correction: f32;
        let wetness: f32 = control_dry_wet;
        let dryness: f32 = (1.0 - f64::from(wetness)) as f32;
        let mut count: i32;
        {
            count = 1;
            while count < 165 {
                self.t[count as usize] = (self.p[count as usize] as f32 * scale_direct) as i32;
                count += 1;
            }
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            self.cycle += 1;
            if self.cycle == cycle_end {
                if self.d_count < 0 || self.d_count > 22050 {
                    self.d_count = 22050;
                }
                self.d[(self.d_count + 22050) as usize] = {
                    self.d[self.d_count as usize] = input_sample_l + input_sample_r;
                    self.d[self.d_count as usize]
                };
                self.d_count -= 1;
                self.duty_cycle = i32::wrapping_add(self.duty_cycle, 1);
                if self.duty_cycle as f32 > scale_direct {
                    self.duty_cycle = 1;
                    self.t[self.pitch_counter as usize] =
                        i32::wrapping_add(self.t[self.pitch_counter as usize], self.increment);
                    self.pitch_counter = i32::wrapping_add(self.pitch_counter, 1);
                    if self.pitch_counter > range_direct {
                        if self.increment == 1 {
                            self.pitch_counter = 1;
                            if self.t[1] as f32 > 11.0f32 * scale_direct + 1000.0f32 {
                                self.increment = -1;
                            }
                        } else {
                            self.pitch_counter = 1;
                            if (self.t[1] as f32) < 11.0f32 * scale_direct {
                                self.increment = 1;
                                {
                                    count = 1;
                                    while count < 165 {
                                        self.t[count as usize] =
                                            (self.p[count as usize] as f32 * scale_direct) as i32;
                                        count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                buffer_l = 0;
                buffer_r = 0;
                {
                    let selector = range_direct;
                    let mut active = false;
                    active |= selector == 164;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[164]) as usize] * self.out_l[164])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[164]) as usize] * self.out_r[164])
                                as i32,
                        );
                    }
                    active |= selector == 163;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[163]) as usize] * self.out_l[163])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[163]) as usize] * self.out_r[163])
                                as i32,
                        );
                    }
                    active |= selector == 162;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[162]) as usize] * self.out_l[162])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[162]) as usize] * self.out_r[162])
                                as i32,
                        );
                    }
                    active |= selector == 161;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[161]) as usize] * self.out_l[161])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[161]) as usize] * self.out_r[161])
                                as i32,
                        );
                    }
                    active |= selector == 160;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[160]) as usize] * self.out_l[160])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[160]) as usize] * self.out_r[160])
                                as i32,
                        );
                    }
                    active |= selector == 159;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[159]) as usize] * self.out_l[159])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[159]) as usize] * self.out_r[159])
                                as i32,
                        );
                    }
                    active |= selector == 158;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[158]) as usize] * self.out_l[158])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[158]) as usize] * self.out_r[158])
                                as i32,
                        );
                    }
                    active |= selector == 157;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[157]) as usize] * self.out_l[157])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[157]) as usize] * self.out_r[157])
                                as i32,
                        );
                    }
                    active |= selector == 156;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[156]) as usize] * self.out_l[156])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[156]) as usize] * self.out_r[156])
                                as i32,
                        );
                    }
                    active |= selector == 155;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[155]) as usize] * self.out_l[155])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[155]) as usize] * self.out_r[155])
                                as i32,
                        );
                    }
                    active |= selector == 154;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[154]) as usize] * self.out_l[154])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[154]) as usize] * self.out_r[154])
                                as i32,
                        );
                    }
                    active |= selector == 153;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[153]) as usize] * self.out_l[153])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[153]) as usize] * self.out_r[153])
                                as i32,
                        );
                    }
                    active |= selector == 152;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[152]) as usize] * self.out_l[152])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[152]) as usize] * self.out_r[152])
                                as i32,
                        );
                    }
                    active |= selector == 151;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[151]) as usize] * self.out_l[151])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[151]) as usize] * self.out_r[151])
                                as i32,
                        );
                    }
                    active |= selector == 150;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[150]) as usize] * self.out_l[150])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[150]) as usize] * self.out_r[150])
                                as i32,
                        );
                    }
                    active |= selector == 149;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[149]) as usize] * self.out_l[149])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[149]) as usize] * self.out_r[149])
                                as i32,
                        );
                    }
                    active |= selector == 148;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[148]) as usize] * self.out_l[148])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[148]) as usize] * self.out_r[148])
                                as i32,
                        );
                    }
                    active |= selector == 147;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[147]) as usize] * self.out_l[147])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[147]) as usize] * self.out_r[147])
                                as i32,
                        );
                    }
                    active |= selector == 146;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[146]) as usize] * self.out_l[146])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[146]) as usize] * self.out_r[146])
                                as i32,
                        );
                    }
                    active |= selector == 145;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[145]) as usize] * self.out_l[145])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[145]) as usize] * self.out_r[145])
                                as i32,
                        );
                    }
                    active |= selector == 144;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[144]) as usize] * self.out_l[144])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[144]) as usize] * self.out_r[144])
                                as i32,
                        );
                    }
                    active |= selector == 143;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[143]) as usize] * self.out_l[143])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[143]) as usize] * self.out_r[143])
                                as i32,
                        );
                    }
                    active |= selector == 142;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[142]) as usize] * self.out_l[142])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[142]) as usize] * self.out_r[142])
                                as i32,
                        );
                    }
                    active |= selector == 141;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[141]) as usize] * self.out_l[141])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[141]) as usize] * self.out_r[141])
                                as i32,
                        );
                    }
                    active |= selector == 140;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[140]) as usize] * self.out_l[140])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[140]) as usize] * self.out_r[140])
                                as i32,
                        );
                    }
                    active |= selector == 139;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[139]) as usize] * self.out_l[139])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[139]) as usize] * self.out_r[139])
                                as i32,
                        );
                    }
                    active |= selector == 138;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[138]) as usize] * self.out_l[138])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[138]) as usize] * self.out_r[138])
                                as i32,
                        );
                    }
                    active |= selector == 137;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[137]) as usize] * self.out_l[137])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[137]) as usize] * self.out_r[137])
                                as i32,
                        );
                    }
                    active |= selector == 136;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[136]) as usize] * self.out_l[136])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[136]) as usize] * self.out_r[136])
                                as i32,
                        );
                    }
                    active |= selector == 135;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[135]) as usize] * self.out_l[135])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[135]) as usize] * self.out_r[135])
                                as i32,
                        );
                    }
                    active |= selector == 134;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[134]) as usize] * self.out_l[134])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[134]) as usize] * self.out_r[134])
                                as i32,
                        );
                    }
                    active |= selector == 133;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[133]) as usize] * self.out_l[133])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[133]) as usize] * self.out_r[133])
                                as i32,
                        );
                    }
                    active |= selector == 132;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[132]) as usize] * self.out_l[132])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[132]) as usize] * self.out_r[132])
                                as i32,
                        );
                    }
                    active |= selector == 131;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[131]) as usize] * self.out_l[131])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[131]) as usize] * self.out_r[131])
                                as i32,
                        );
                    }
                    active |= selector == 130;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[130]) as usize] * self.out_l[130])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[130]) as usize] * self.out_r[130])
                                as i32,
                        );
                    }
                    active |= selector == 129;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[129]) as usize] * self.out_l[129])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[129]) as usize] * self.out_r[129])
                                as i32,
                        );
                    }
                    active |= selector == 128;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[128]) as usize] * self.out_l[128])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[128]) as usize] * self.out_r[128])
                                as i32,
                        );
                    }
                    active |= selector == 127;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[127]) as usize] * self.out_l[127])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[127]) as usize] * self.out_r[127])
                                as i32,
                        );
                    }
                    active |= selector == 126;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[126]) as usize] * self.out_l[126])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[126]) as usize] * self.out_r[126])
                                as i32,
                        );
                    }
                    active |= selector == 125;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[125]) as usize] * self.out_l[125])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[125]) as usize] * self.out_r[125])
                                as i32,
                        );
                    }
                    active |= selector == 124;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[124]) as usize] * self.out_l[124])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[124]) as usize] * self.out_r[124])
                                as i32,
                        );
                    }
                    active |= selector == 123;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[123]) as usize] * self.out_l[123])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[123]) as usize] * self.out_r[123])
                                as i32,
                        );
                    }
                    active |= selector == 122;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[122]) as usize] * self.out_l[122])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[122]) as usize] * self.out_r[122])
                                as i32,
                        );
                    }
                    active |= selector == 121;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[121]) as usize] * self.out_l[121])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[121]) as usize] * self.out_r[121])
                                as i32,
                        );
                    }
                    active |= selector == 120;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[120]) as usize] * self.out_l[120])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[120]) as usize] * self.out_r[120])
                                as i32,
                        );
                    }
                    active |= selector == 119;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[119]) as usize] * self.out_l[119])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[119]) as usize] * self.out_r[119])
                                as i32,
                        );
                    }
                    active |= selector == 118;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[118]) as usize] * self.out_l[118])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[118]) as usize] * self.out_r[118])
                                as i32,
                        );
                    }
                    active |= selector == 117;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[117]) as usize] * self.out_l[117])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[117]) as usize] * self.out_r[117])
                                as i32,
                        );
                    }
                    active |= selector == 116;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[116]) as usize] * self.out_l[116])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[116]) as usize] * self.out_r[116])
                                as i32,
                        );
                    }
                    active |= selector == 115;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[115]) as usize] * self.out_l[115])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[115]) as usize] * self.out_r[115])
                                as i32,
                        );
                    }
                    active |= selector == 114;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[114]) as usize] * self.out_l[114])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[114]) as usize] * self.out_r[114])
                                as i32,
                        );
                    }
                    active |= selector == 113;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[113]) as usize] * self.out_l[113])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[113]) as usize] * self.out_r[113])
                                as i32,
                        );
                    }
                    active |= selector == 112;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[112]) as usize] * self.out_l[112])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[112]) as usize] * self.out_r[112])
                                as i32,
                        );
                    }
                    active |= selector == 111;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[111]) as usize] * self.out_l[111])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[111]) as usize] * self.out_r[111])
                                as i32,
                        );
                    }
                    active |= selector == 110;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[110]) as usize] * self.out_l[110])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[110]) as usize] * self.out_r[110])
                                as i32,
                        );
                    }
                    active |= selector == 109;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[109]) as usize] * self.out_l[109])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[109]) as usize] * self.out_r[109])
                                as i32,
                        );
                    }
                    active |= selector == 108;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[108]) as usize] * self.out_l[108])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[108]) as usize] * self.out_r[108])
                                as i32,
                        );
                    }
                    active |= selector == 107;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[107]) as usize] * self.out_l[107])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[107]) as usize] * self.out_r[107])
                                as i32,
                        );
                    }
                    active |= selector == 106;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[106]) as usize] * self.out_l[106])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[106]) as usize] * self.out_r[106])
                                as i32,
                        );
                    }
                    active |= selector == 105;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[105]) as usize] * self.out_l[105])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[105]) as usize] * self.out_r[105])
                                as i32,
                        );
                    }
                    active |= selector == 104;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[104]) as usize] * self.out_l[104])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[104]) as usize] * self.out_r[104])
                                as i32,
                        );
                    }
                    active |= selector == 103;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[103]) as usize] * self.out_l[103])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[103]) as usize] * self.out_r[103])
                                as i32,
                        );
                    }
                    active |= selector == 102;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[102]) as usize] * self.out_l[102])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[102]) as usize] * self.out_r[102])
                                as i32,
                        );
                    }
                    active |= selector == 101;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[101]) as usize] * self.out_l[101])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[101]) as usize] * self.out_r[101])
                                as i32,
                        );
                    }
                    active |= selector == 100;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[100]) as usize] * self.out_l[100])
                                as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[100]) as usize] * self.out_r[100])
                                as i32,
                        );
                    }
                    active |= selector == 99;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[99]) as usize] * self.out_l[99]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[99]) as usize] * self.out_r[99]) as i32,
                        );
                    }
                    active |= selector == 98;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[98]) as usize] * self.out_l[98]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[98]) as usize] * self.out_r[98]) as i32,
                        );
                    }
                    active |= selector == 97;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[97]) as usize] * self.out_l[97]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[97]) as usize] * self.out_r[97]) as i32,
                        );
                    }
                    active |= selector == 96;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[96]) as usize] * self.out_l[96]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[96]) as usize] * self.out_r[96]) as i32,
                        );
                    }
                    active |= selector == 95;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[95]) as usize] * self.out_l[95]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[95]) as usize] * self.out_r[95]) as i32,
                        );
                    }
                    active |= selector == 94;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[94]) as usize] * self.out_l[94]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[94]) as usize] * self.out_r[94]) as i32,
                        );
                    }
                    active |= selector == 93;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[93]) as usize] * self.out_l[93]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[93]) as usize] * self.out_r[93]) as i32,
                        );
                    }
                    active |= selector == 92;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[92]) as usize] * self.out_l[92]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[92]) as usize] * self.out_r[92]) as i32,
                        );
                    }
                    active |= selector == 91;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[91]) as usize] * self.out_l[91]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[91]) as usize] * self.out_r[91]) as i32,
                        );
                    }
                    active |= selector == 90;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[90]) as usize] * self.out_l[90]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[90]) as usize] * self.out_r[90]) as i32,
                        );
                    }
                    active |= selector == 89;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[89]) as usize] * self.out_l[89]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[89]) as usize] * self.out_r[89]) as i32,
                        );
                    }
                    active |= selector == 88;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[88]) as usize] * self.out_l[88]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[88]) as usize] * self.out_r[88]) as i32,
                        );
                    }
                    active |= selector == 87;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[87]) as usize] * self.out_l[87]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[87]) as usize] * self.out_r[87]) as i32,
                        );
                    }
                    active |= selector == 86;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[86]) as usize] * self.out_l[86]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[86]) as usize] * self.out_r[86]) as i32,
                        );
                    }
                    active |= selector == 85;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[85]) as usize] * self.out_l[85]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[85]) as usize] * self.out_r[85]) as i32,
                        );
                    }
                    active |= selector == 84;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[84]) as usize] * self.out_l[84]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[84]) as usize] * self.out_r[84]) as i32,
                        );
                    }
                    active |= selector == 83;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[83]) as usize] * self.out_l[83]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[83]) as usize] * self.out_r[83]) as i32,
                        );
                    }
                    active |= selector == 82;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[82]) as usize] * self.out_l[82]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[82]) as usize] * self.out_r[82]) as i32,
                        );
                    }
                    active |= selector == 81;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[81]) as usize] * self.out_l[81]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[81]) as usize] * self.out_r[81]) as i32,
                        );
                    }
                    active |= selector == 80;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[80]) as usize] * self.out_l[80]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[80]) as usize] * self.out_r[80]) as i32,
                        );
                    }
                    active |= selector == 79;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[79]) as usize] * self.out_l[79]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[79]) as usize] * self.out_r[79]) as i32,
                        );
                    }
                    active |= selector == 78;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[78]) as usize] * self.out_l[78]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[78]) as usize] * self.out_r[78]) as i32,
                        );
                    }
                    active |= selector == 77;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[77]) as usize] * self.out_l[77]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[77]) as usize] * self.out_r[77]) as i32,
                        );
                    }
                    active |= selector == 76;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[76]) as usize] * self.out_l[76]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[76]) as usize] * self.out_r[76]) as i32,
                        );
                    }
                    active |= selector == 75;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[75]) as usize] * self.out_l[75]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[75]) as usize] * self.out_r[75]) as i32,
                        );
                    }
                    active |= selector == 74;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[74]) as usize] * self.out_l[74]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[74]) as usize] * self.out_r[74]) as i32,
                        );
                    }
                    active |= selector == 73;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[73]) as usize] * self.out_l[73]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[73]) as usize] * self.out_r[73]) as i32,
                        );
                    }
                    active |= selector == 72;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[72]) as usize] * self.out_l[72]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[72]) as usize] * self.out_r[72]) as i32,
                        );
                    }
                    active |= selector == 71;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[71]) as usize] * self.out_l[71]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[71]) as usize] * self.out_r[71]) as i32,
                        );
                    }
                    active |= selector == 70;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[70]) as usize] * self.out_l[70]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[70]) as usize] * self.out_r[70]) as i32,
                        );
                    }
                    active |= selector == 69;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[69]) as usize] * self.out_l[69]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[69]) as usize] * self.out_r[69]) as i32,
                        );
                    }
                    active |= selector == 68;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[68]) as usize] * self.out_l[68]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[68]) as usize] * self.out_r[68]) as i32,
                        );
                    }
                    active |= selector == 67;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[67]) as usize] * self.out_l[67]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[67]) as usize] * self.out_r[67]) as i32,
                        );
                    }
                    active |= selector == 66;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[66]) as usize] * self.out_l[66]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[66]) as usize] * self.out_r[66]) as i32,
                        );
                    }
                    active |= selector == 65;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[65]) as usize] * self.out_l[65]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[65]) as usize] * self.out_r[65]) as i32,
                        );
                    }
                    active |= selector == 64;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[64]) as usize] * self.out_l[64]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[64]) as usize] * self.out_r[64]) as i32,
                        );
                    }
                    active |= selector == 63;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[63]) as usize] * self.out_l[63]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[63]) as usize] * self.out_r[63]) as i32,
                        );
                    }
                    active |= selector == 62;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[62]) as usize] * self.out_l[62]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[62]) as usize] * self.out_r[62]) as i32,
                        );
                    }
                    active |= selector == 61;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[61]) as usize] * self.out_l[61]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[61]) as usize] * self.out_r[61]) as i32,
                        );
                    }
                    active |= selector == 60;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[60]) as usize] * self.out_l[60]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[60]) as usize] * self.out_r[60]) as i32,
                        );
                    }
                    active |= selector == 59;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[59]) as usize] * self.out_l[59]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[59]) as usize] * self.out_r[59]) as i32,
                        );
                    }
                    active |= selector == 58;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[58]) as usize] * self.out_l[58]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[58]) as usize] * self.out_r[58]) as i32,
                        );
                    }
                    active |= selector == 57;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[57]) as usize] * self.out_l[57]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[57]) as usize] * self.out_r[57]) as i32,
                        );
                    }
                    active |= selector == 56;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[56]) as usize] * self.out_l[56]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[56]) as usize] * self.out_r[56]) as i32,
                        );
                    }
                    active |= selector == 55;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[55]) as usize] * self.out_l[55]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[55]) as usize] * self.out_r[55]) as i32,
                        );
                    }
                    active |= selector == 54;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[54]) as usize] * self.out_l[54]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[54]) as usize] * self.out_r[54]) as i32,
                        );
                    }
                    active |= selector == 53;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[53]) as usize] * self.out_l[53]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[53]) as usize] * self.out_r[53]) as i32,
                        );
                    }
                    active |= selector == 52;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[52]) as usize] * self.out_l[52]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[52]) as usize] * self.out_r[52]) as i32,
                        );
                    }
                    active |= selector == 51;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[51]) as usize] * self.out_l[51]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[51]) as usize] * self.out_r[51]) as i32,
                        );
                    }
                    active |= selector == 50;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[50]) as usize] * self.out_l[50]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[50]) as usize] * self.out_r[50]) as i32,
                        );
                    }
                    active |= selector == 49;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[49]) as usize] * self.out_l[49]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[49]) as usize] * self.out_r[49]) as i32,
                        );
                    }
                    active |= selector == 48;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[48]) as usize] * self.out_l[48]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[48]) as usize] * self.out_r[48]) as i32,
                        );
                    }
                    active |= selector == 47;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[47]) as usize] * self.out_l[47]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[47]) as usize] * self.out_r[47]) as i32,
                        );
                    }
                    active |= selector == 46;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[46]) as usize] * self.out_l[46]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[46]) as usize] * self.out_r[46]) as i32,
                        );
                    }
                    active |= selector == 45;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[45]) as usize] * self.out_l[45]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[45]) as usize] * self.out_r[45]) as i32,
                        );
                    }
                    active |= selector == 44;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[44]) as usize] * self.out_l[44]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[44]) as usize] * self.out_r[44]) as i32,
                        );
                    }
                    active |= selector == 43;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[43]) as usize] * self.out_l[43]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[43]) as usize] * self.out_r[43]) as i32,
                        );
                    }
                    active |= selector == 42;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[42]) as usize] * self.out_l[42]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[42]) as usize] * self.out_r[42]) as i32,
                        );
                    }
                    active |= selector == 41;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[41]) as usize] * self.out_l[41]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[41]) as usize] * self.out_r[41]) as i32,
                        );
                    }
                    active |= selector == 40;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[40]) as usize] * self.out_l[40]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[40]) as usize] * self.out_r[40]) as i32,
                        );
                    }
                    active |= selector == 39;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[39]) as usize] * self.out_l[39]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[39]) as usize] * self.out_r[39]) as i32,
                        );
                    }
                    active |= selector == 38;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[38]) as usize] * self.out_l[38]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[38]) as usize] * self.out_r[38]) as i32,
                        );
                    }
                    active |= selector == 37;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[37]) as usize] * self.out_l[37]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[37]) as usize] * self.out_r[37]) as i32,
                        );
                    }
                    active |= selector == 36;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[36]) as usize] * self.out_l[36]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[36]) as usize] * self.out_r[36]) as i32,
                        );
                    }
                    active |= selector == 35;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[35]) as usize] * self.out_l[35]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[35]) as usize] * self.out_r[35]) as i32,
                        );
                    }
                    active |= selector == 34;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[34]) as usize] * self.out_l[34]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[34]) as usize] * self.out_r[34]) as i32,
                        );
                    }
                    active |= selector == 33;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[33]) as usize] * self.out_l[33]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[33]) as usize] * self.out_r[33]) as i32,
                        );
                    }
                    active |= selector == 32;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[32]) as usize] * self.out_l[32]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[32]) as usize] * self.out_r[32]) as i32,
                        );
                    }
                    active |= selector == 31;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[31]) as usize] * self.out_l[31]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[31]) as usize] * self.out_r[31]) as i32,
                        );
                    }
                    active |= selector == 30;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[30]) as usize] * self.out_l[30]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[30]) as usize] * self.out_r[30]) as i32,
                        );
                    }
                    active |= selector == 29;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[29]) as usize] * self.out_l[29]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[29]) as usize] * self.out_r[29]) as i32,
                        );
                    }
                    active |= selector == 28;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[28]) as usize] * self.out_l[28]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[28]) as usize] * self.out_r[28]) as i32,
                        );
                    }
                    active |= selector == 27;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[27]) as usize] * self.out_l[27]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[27]) as usize] * self.out_r[27]) as i32,
                        );
                    }
                    active |= selector == 26;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[26]) as usize] * self.out_l[26]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[26]) as usize] * self.out_r[26]) as i32,
                        );
                    }
                    active |= selector == 25;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[25]) as usize] * self.out_l[25]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[25]) as usize] * self.out_r[25]) as i32,
                        );
                    }
                    active |= selector == 24;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[24]) as usize] * self.out_l[24]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[24]) as usize] * self.out_r[24]) as i32,
                        );
                    }
                    active |= selector == 23;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[23]) as usize] * self.out_l[23]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[23]) as usize] * self.out_r[23]) as i32,
                        );
                    }
                    active |= selector == 22;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[22]) as usize] * self.out_l[22]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[22]) as usize] * self.out_r[22]) as i32,
                        );
                    }
                    active |= selector == 21;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[21]) as usize] * self.out_l[21]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[21]) as usize] * self.out_r[21]) as i32,
                        );
                    }
                    active |= selector == 20;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[20]) as usize] * self.out_l[20]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[20]) as usize] * self.out_r[20]) as i32,
                        );
                    }
                    active |= selector == 19;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[19]) as usize] * self.out_l[19]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[19]) as usize] * self.out_r[19]) as i32,
                        );
                    }
                    active |= selector == 18;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[18]) as usize] * self.out_l[18]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[18]) as usize] * self.out_r[18]) as i32,
                        );
                    }
                    active |= selector == 17;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[17]) as usize] * self.out_l[17]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[17]) as usize] * self.out_r[17]) as i32,
                        );
                    }
                    active |= selector == 16;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[16]) as usize] * self.out_l[16]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[16]) as usize] * self.out_r[16]) as i32,
                        );
                    }
                    active |= selector == 15;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[15]) as usize] * self.out_l[15]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[15]) as usize] * self.out_r[15]) as i32,
                        );
                    }
                    active |= selector == 14;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[14]) as usize] * self.out_l[14]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[14]) as usize] * self.out_r[14]) as i32,
                        );
                    }
                    active |= selector == 13;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[13]) as usize] * self.out_l[13]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[13]) as usize] * self.out_r[13]) as i32,
                        );
                    }
                    active |= selector == 12;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[12]) as usize] * self.out_l[12]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[12]) as usize] * self.out_r[12]) as i32,
                        );
                    }
                    active |= selector == 11;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[11]) as usize] * self.out_l[11]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[11]) as usize] * self.out_r[11]) as i32,
                        );
                    }
                    active |= selector == 10;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[10]) as usize] * self.out_l[10]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[10]) as usize] * self.out_r[10]) as i32,
                        );
                    }
                    active |= selector == 9;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[9]) as usize] * self.out_l[9]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[9]) as usize] * self.out_r[9]) as i32,
                        );
                    }
                    active |= selector == 8;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[8]) as usize] * self.out_l[8]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[8]) as usize] * self.out_r[8]) as i32,
                        );
                    }
                    active |= selector == 7;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[7]) as usize] * self.out_l[7]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[7]) as usize] * self.out_r[7]) as i32,
                        );
                    }
                    active |= selector == 6;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[6]) as usize] * self.out_l[6]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[6]) as usize] * self.out_r[6]) as i32,
                        );
                    }
                    active |= selector == 5;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[5]) as usize] * self.out_l[5]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[5]) as usize] * self.out_r[5]) as i32,
                        );
                    }
                    active |= selector == 4;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[4]) as usize] * self.out_l[4]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[4]) as usize] * self.out_r[4]) as i32,
                        );
                    }
                    active |= selector == 3;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[3]) as usize] * self.out_l[3]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[3]) as usize] * self.out_r[3]) as i32,
                        );
                    }
                    active |= selector == 2;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[2]) as usize] * self.out_l[2]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[2]) as usize] * self.out_r[2]) as i32,
                        );
                    }
                    active |= selector == 1;
                    if active {
                        buffer_l = i32::wrapping_add(
                            buffer_l,
                            (self.d[(self.d_count + self.t[1]) as usize] * self.out_l[1]) as i32,
                        );
                        buffer_r = i32::wrapping_add(
                            buffer_r,
                            (self.d[(self.d_count + self.t[1]) as usize] * self.out_r[1]) as i32,
                        );
                    }
                }
                input_sample_l = f64::from(buffer_l);
                input_sample_r = f64::from(buffer_r);
                self.wear_r[9] = self.wear_r[8];
                self.wear_r[8] = self.wear_r[7];
                self.wear_r[7] = self.wear_r[6];
                self.wear_r[6] = self.wear_r[5];
                self.wear_r[5] = self.wear_r[4];
                self.wear_r[4] = self.wear_r[3];
                self.wear_r[3] = self.wear_r[2];
                self.wear_r[2] = self.wear_r[1];
                self.wear_r[1] = self.wear_r[0];
                self.wear_r[0] = f64::from({
                    accumulator_sample = (input_sample_r - self.wear_r_prev) as f32;
                    accumulator_sample
                });
                accumulator_sample = (f64::from(accumulator_sample) * (self.factor[0])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[1] * self.factor[1])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[2] * self.factor[2])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[3] * self.factor[3])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[4] * self.factor[4])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[5] * self.factor[5])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[6] * self.factor[6])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[7] * self.factor[7])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[8] * self.factor[8])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_r[9] * self.factor[9])) as f32;
                correction =
                    (input_sample_r - self.wear_r_prev + f64::from(accumulator_sample)) as f32;
                self.wear_r_prev = input_sample_r;
                input_sample_r += f64::from(correction);
                self.wear_l[9] = self.wear_l[8];
                self.wear_l[8] = self.wear_l[7];
                self.wear_l[7] = self.wear_l[6];
                self.wear_l[6] = self.wear_l[5];
                self.wear_l[5] = self.wear_l[4];
                self.wear_l[4] = self.wear_l[3];
                self.wear_l[3] = self.wear_l[2];
                self.wear_l[2] = self.wear_l[1];
                self.wear_l[1] = self.wear_l[0];
                self.wear_l[0] = f64::from({
                    accumulator_sample = (input_sample_l - self.wear_l_prev) as f32;
                    accumulator_sample
                });
                accumulator_sample = (f64::from(accumulator_sample) * (self.factor[0])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[1] * self.factor[1])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[2] * self.factor[2])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[3] * self.factor[3])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[4] * self.factor[4])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[5] * self.factor[5])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[6] * self.factor[6])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[7] * self.factor[7])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[8] * self.factor[8])) as f32;
                accumulator_sample =
                    (f64::from(accumulator_sample) + (self.wear_l[9] * self.factor[9])) as f32;
                correction =
                    (input_sample_l - self.wear_l_prev + f64::from(accumulator_sample)) as f32;
                self.wear_l_prev = input_sample_l;
                input_sample_l += f64::from(correction);
                input_sample_l /= f64::from(output_pad);
                input_sample_r /= f64::from(output_pad);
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
            dry_sample_l *= f64::from(dryness);
            dry_sample_r *= f64::from(dryness);
            input_sample_l *= f64::from(wetness);
            input_sample_r *= f64::from(wetness);
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
