//! kRockstar · Airwindows (MIT)
use crate::reverb::matrix::{EarlyMatrix, LateMatrix, Topology};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kRockstar",
    "rskrok",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Positin", 1.0),
        Parameter::new("DownRez", 1.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_AR: usize = 1;
const BEZ_BL: usize = 2;
const BEZ_BR: usize = 3;
const BEZ_CL: usize = 4;
const BEZ_CR: usize = 5;
const BEZ_SAMP_L: usize = 6;
const BEZ_SAMP_R: usize = 7;
const BEZ_CYCLE: usize = 8;
const LATE_DELAYS: [[usize; 6]; 6] = [
    [17, 204, 173, 29, 151, 372],
    [1090, 132, 71, 215, 1558, 61],
    [32, 71, 938, 1695, 129, 11],
    [131, 1682, 103, 107, 109, 113],
    [800, 60, 40, 157, 149, 1580],
    [157, 1645, 28, 6, 179, 600],
];
#[derive(Debug)]
struct State {
    early: EarlyMatrix,
    late: LateMatrix,
    bez: [f64; 9],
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
    last_dark_l: f64,
    last_dark_r: f64,
    avg_pos: i32,
    room_noise_l: f64,
    room_noise_r: f64,
    room_timer_l: i32,
    room_timer_r: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            early: EarlyMatrix::initialize(LATE_DELAYS, old.as_deref_mut().map(|s| &mut s.early)),
            late: LateMatrix::initialize(LATE_DELAYS, old.map(|s| &mut s.late)),
            bez: [0.0; 9],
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
            last_dark_l: 0.0,
            last_dark_r: 0.0,
            avg_pos: 0,
            room_noise_l: 0.0,
            room_noise_r: 0.0006,
            room_timer_l: 0,
            room_timer_r: 0,
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_regen, control_positin, control_down_rez, control_dry_wet] = params;
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let mut slewsing: i32 = f64::floor(overallscale * 2.0) as i32;
        slewsing = slewsing.clamp(2, 32);
        let reg6n: f64 = (1.0 - f64::powf(1.0 - f64::from(control_regen), 3.0)) * 0.0013425;
        let regen_max: f64 = 0.0013425;
        let early_target = self.early.lengths_for(control_positin);
        let mut down_rez: f64 =
            f64::from(control_down_rez) * (overallscale / (overallscale + 0.99999)) / overallscale;
        down_rez = f64::min(f64::max(down_rez, 0.0005), 1.0 / overallscale);
        let bez_fraction: i32 = (1.0 / down_rez) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        down_rez = 0.99999999 / f64::from(bez_fraction);
        bez_trim = 1.0 - down_rez * bez_trim;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.bez[BEZ_CYCLE] += down_rez;
            self.bez[BEZ_SAMP_L] += input_sample_l * down_rez;
            self.bez[BEZ_SAMP_R] += input_sample_r * down_rez;
            if self.bez[BEZ_CYCLE] > bez_trim {
                self.bez[BEZ_CYCLE] = 0.0;
                self.early
                    .retune_if_quiet(&early_target, [input_sample_l, input_sample_r]);
                input_sample_l = self.bez[BEZ_SAMP_L];
                input_sample_r = self.bez[BEZ_SAMP_R];
                let [early_reflection_l, early_reflection_r] =
                    self.early.process([input_sample_l, input_sample_r]);
                let mut apply_nonlin: f64 = 1.0
                    - f64::min(
                        f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)),
                        1.0,
                    );
                apply_nonlin = 1.0 - apply_nonlin * apply_nonlin;
                input_sample_l -= early_reflection_l;
                input_sample_r -= early_reflection_r;
                self.room_timer_l += 1;
                if self.room_timer_l > 13 {
                    self.room_timer_l = 0;
                    if self.room_noise_l > 0.0 {
                        self.room_noise_l -=
                            f64::abs(f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5)
                                * 0.125;
                    } else {
                        self.room_noise_l +=
                            f64::abs(f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5)
                                * 0.125;
                    }
                } else {
                    self.room_noise_l +=
                        (f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5) * 0.125;
                }
                self.room_timer_r += 1;
                if self.room_timer_r > 4 {
                    self.room_timer_r = 0;
                    if self.room_noise_r > f64::min(reg6n + apply_nonlin * 0.0002, regen_max) {
                        self.room_noise_r -=
                            f64::abs(f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5)
                                * 7.629394531e-06;
                    } else {
                        self.room_noise_r +=
                            f64::abs(f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5)
                                * 7.629394531e-06;
                    }
                } else {
                    self.room_noise_r += (f64::from(self.noise.right) / crate::noise::UINT_MAX
                        - 0.5)
                        * 7.629394531e-06;
                }
                [input_sample_l, input_sample_r] = self.late.process(
                    [input_sample_l, input_sample_r],
                    self.room_noise_r,
                    0.001953125,
                    Topology::AveragedHouseholder {
                        noise: self.room_noise_l,
                    },
                );
                input_sample_l += early_reflection_l;
                input_sample_r += early_reflection_r;
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let x_: f64 = self.bez[BEZ_CYCLE];
            input_sample_l = (self.bez[BEZ_BL]
                + self.bez[BEZ_CL] * (1.0 - x_) * (1.0 - x_)
                + self.bez[BEZ_BL] * 2.0 * (1.0 - x_) * x_
                + self.bez[BEZ_AL] * x_ * x_)
                * -0.0625;
            input_sample_r = (self.bez[BEZ_BR]
                + self.bez[BEZ_CR] * (1.0 - x_) * (1.0 - x_)
                + self.bez[BEZ_BR] * 2.0 * (1.0 - x_) * x_
                + self.bez[BEZ_AR] * x_ * x_)
                * -0.0625;
            let mut dark_sample_l: f64 = input_sample_l;
            let mut dark_sample_r: f64 = input_sample_r;
            if self.avg_pos > 31 {
                self.avg_pos = 0;
            }
            if slewsing > 31 {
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
            if slewsing > 15 {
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
            if slewsing > 7 {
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
            if slewsing > 3 {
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
            if slewsing > 1 {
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
                f64::abs(self.last_dark_l - input_sample_l) * 0.096 * overallscale,
                1.0,
            );
            avg_slew_l = 1.0 - (1.0 - avg_slew_l * 1.0 - avg_slew_l);
            input_sample_l = input_sample_l * (1.0 - avg_slew_l) + dark_sample_l * avg_slew_l;
            self.last_dark_l = dark_sample_l;
            let mut avg_slew_r: f64 = f64::min(
                f64::abs(self.last_dark_r - input_sample_r) * 0.096 * overallscale,
                1.0,
            );
            avg_slew_r = 1.0 - (1.0 - avg_slew_r * 1.0 - avg_slew_r);
            input_sample_r = input_sample_r * (1.0 - avg_slew_r) + dark_sample_r * avg_slew_r;
            self.last_dark_r = dark_sample_r;
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
