//! Air2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Air2",
    "rsaiys",
    &[
        Parameter::new("Hiss", 0.5).linear(-1.0, 1.0),
        Parameter::new("Glitter", 0.5).linear(-1.0, 1.0),
        Parameter::new("Air", 0.5).linear(-1.0, 1.0),
        Parameter::new("Silk", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    last_ref_l: [f64; 10],
    last_ref_r: [f64; 10],
    cycle: i32,
    air_prev_al: f64,
    air_even_al: f64,
    air_odd_al: f64,
    air_factor_al: f64,
    air_prev_bl: f64,
    air_even_bl: f64,
    air_odd_bl: f64,
    air_factor_bl: f64,
    air_prev_cl: f64,
    air_even_cl: f64,
    air_odd_cl: f64,
    air_factor_cl: f64,
    triplet_prev_l: f64,
    triplet_mid_l: f64,
    triplet_al: f64,
    triplet_bl: f64,
    triplet_cl: f64,
    triplet_factor_l: f64,
    air_prev_ar: f64,
    air_even_ar: f64,
    air_odd_ar: f64,
    air_factor_ar: f64,
    air_prev_br: f64,
    air_even_br: f64,
    air_odd_br: f64,
    air_factor_br: f64,
    air_prev_cr: f64,
    air_even_cr: f64,
    air_odd_cr: f64,
    air_factor_cr: f64,
    triplet_prev_r: f64,
    triplet_mid_r: f64,
    triplet_ar: f64,
    triplet_br: f64,
    triplet_cr: f64,
    triplet_factor_r: f64,
    flip_a: bool,
    flip_b: bool,
    flop: bool,
    count: i32,
    postsine: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            last_ref_l: [0.0; 10],
            last_ref_r: [0.0; 10],
            cycle: 0,
            air_prev_al: 0.0,
            air_even_al: 0.0,
            air_odd_al: 0.0,
            air_factor_al: 0.0,
            air_prev_bl: 0.0,
            air_even_bl: 0.0,
            air_odd_bl: 0.0,
            air_factor_bl: 0.0,
            air_prev_cl: 0.0,
            air_even_cl: 0.0,
            air_odd_cl: 0.0,
            air_factor_cl: 0.0,
            triplet_prev_l: 0.0,
            triplet_mid_l: 0.0,
            triplet_al: 0.0,
            triplet_bl: 0.0,
            triplet_cl: 0.0,
            triplet_factor_l: 0.0,
            air_prev_ar: 0.0,
            air_even_ar: 0.0,
            air_odd_ar: 0.0,
            air_factor_ar: 0.0,
            air_prev_br: 0.0,
            air_even_br: 0.0,
            air_odd_br: 0.0,
            air_factor_br: 0.0,
            air_prev_cr: 0.0,
            air_even_cr: 0.0,
            air_odd_cr: 0.0,
            air_factor_cr: 0.0,
            triplet_prev_r: 0.0,
            triplet_mid_r: 0.0,
            triplet_ar: 0.0,
            triplet_br: 0.0,
            triplet_cr: 0.0,
            triplet_factor_r: 0.0,
            flip_a: false,
            flip_b: false,
            flop: false,
            count: 1,
            postsine: 0.0,
        };
        state.postsine = f64::sin(1.0);
        state
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_hiss, control_glitter, control_air, control_silk, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let mut hi_intensity = f64::from(control_hiss) * 2.0 - 1.0;
        let mut triplet_intensity = f64::from(control_glitter) * 2.0 - 1.0;
        let mut air_intensity = f64::from(control_air) * 2.0 - 1.0;
        if hi_intensity < 0.0 {
            hi_intensity *= 0.57525;
        }
        if triplet_intensity < 0.0 {
            triplet_intensity *= 0.71325;
        }
        if air_intensity < 0.0 {
            air_intensity *= 0.5712;
        }
        hi_intensity = -f64::powf(hi_intensity, 3.0);
        triplet_intensity = -f64::powf(triplet_intensity, 3.0);
        air_intensity = -f64::powf(air_intensity, 3.0);
        let hi_q: f64 = 1.5 + f64::abs(hi_intensity * 0.5);
        let triplet_q: f64 = 1.5 + f64::abs(triplet_intensity * 0.5);
        let air_q: f64 = 1.5 + f64::abs(air_intensity * 0.5);
        let intensity = f64::powf(f64::from(control_silk), 3.0) * 4.0 + 0.0001;
        let mix = f64::from(control_dry_wet);
        let mut drymix: f64 = (1.0 - mix) * 4.0;
        if drymix > 1.0 {
            drymix = 1.0;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            self.cycle += 1;
            if self.cycle == cycle_end {
                let mut correction_l: f64 = 0.0;
                let mut correction_r: f64 = 0.0;
                if f64::abs(hi_intensity) > 0.0001 {
                    self.air_factor_cl = self.air_prev_cl - input_sample_l;
                    self.air_factor_cr = self.air_prev_cr - input_sample_r;
                    if self.flop {
                        self.air_even_cl += self.air_factor_cl;
                        self.air_odd_cl -= self.air_factor_cl;
                        self.air_factor_cl = self.air_even_cl * hi_intensity;
                        self.air_even_cr += self.air_factor_cr;
                        self.air_odd_cr -= self.air_factor_cr;
                        self.air_factor_cr = self.air_even_cr * hi_intensity;
                    } else {
                        self.air_odd_cl += self.air_factor_cl;
                        self.air_even_cl -= self.air_factor_cl;
                        self.air_factor_cl = self.air_odd_cl * hi_intensity;
                        self.air_odd_cr += self.air_factor_cr;
                        self.air_even_cr -= self.air_factor_cr;
                        self.air_factor_cr = self.air_odd_cr * hi_intensity;
                    }
                    self.air_odd_cl =
                        (self.air_odd_cl - (self.air_odd_cl - self.air_even_cl) / 256.0) / hi_q;
                    self.air_even_cl =
                        (self.air_even_cl - (self.air_even_cl - self.air_odd_cl) / 256.0) / hi_q;
                    self.air_prev_cl = input_sample_l;
                    correction_l += self.air_factor_cl;
                    self.air_odd_cr =
                        (self.air_odd_cr - (self.air_odd_cr - self.air_even_cr) / 256.0) / hi_q;
                    self.air_even_cr =
                        (self.air_even_cr - (self.air_even_cr - self.air_odd_cr) / 256.0) / hi_q;
                    self.air_prev_cr = input_sample_r;
                    correction_r += self.air_factor_cr;
                    self.flop = !self.flop;
                }
                if f64::abs(triplet_intensity) > 0.0001 {
                    self.triplet_factor_l = self.triplet_prev_l - input_sample_l;
                    self.triplet_factor_r = self.triplet_prev_r - input_sample_r;
                    if self.count < 1 || self.count > 3 {
                        self.count = 1;
                    }
                    match self.count {
                        1 => {
                            self.triplet_al += self.triplet_factor_l;
                            self.triplet_cl -= self.triplet_factor_l;
                            self.triplet_factor_l = self.triplet_al * triplet_intensity;
                            self.triplet_prev_l = self.triplet_mid_l;
                            self.triplet_mid_l = input_sample_l;
                            self.triplet_ar += self.triplet_factor_r;
                            self.triplet_cr -= self.triplet_factor_r;
                            self.triplet_factor_r = self.triplet_ar * triplet_intensity;
                            self.triplet_prev_r = self.triplet_mid_r;
                            self.triplet_mid_r = input_sample_r;
                        }
                        2 => {
                            self.triplet_bl += self.triplet_factor_l;
                            self.triplet_al -= self.triplet_factor_l;
                            self.triplet_factor_l = self.triplet_bl * triplet_intensity;
                            self.triplet_prev_l = self.triplet_mid_l;
                            self.triplet_mid_l = input_sample_l;
                            self.triplet_br += self.triplet_factor_r;
                            self.triplet_ar -= self.triplet_factor_r;
                            self.triplet_factor_r = self.triplet_br * triplet_intensity;
                            self.triplet_prev_r = self.triplet_mid_r;
                            self.triplet_mid_r = input_sample_r;
                        }
                        3 => {
                            self.triplet_cl += self.triplet_factor_l;
                            self.triplet_bl -= self.triplet_factor_l;
                            self.triplet_factor_l = self.triplet_cl * triplet_intensity;
                            self.triplet_prev_l = self.triplet_mid_l;
                            self.triplet_mid_l = input_sample_l;
                            self.triplet_cr += self.triplet_factor_r;
                            self.triplet_br -= self.triplet_factor_r;
                            self.triplet_factor_r = self.triplet_cr * triplet_intensity;
                            self.triplet_prev_r = self.triplet_mid_r;
                            self.triplet_mid_r = input_sample_r;
                        }
                        _ => {}
                    }
                    self.triplet_al /= triplet_q;
                    self.triplet_bl /= triplet_q;
                    self.triplet_cl /= triplet_q;
                    self.triplet_ar /= triplet_q;
                    self.triplet_br /= triplet_q;
                    self.triplet_cr /= triplet_q;
                    correction_l += self.triplet_factor_l;
                    correction_r += self.triplet_factor_r;
                    self.count += 1;
                }
                if f64::abs(air_intensity) > 0.0001 {
                    if self.flop {
                        self.air_factor_al = self.air_prev_al - input_sample_l;
                        self.air_factor_ar = self.air_prev_ar - input_sample_r;
                        if self.flip_a {
                            self.air_even_al += self.air_factor_al;
                            self.air_odd_al -= self.air_factor_al;
                            self.air_factor_al = self.air_even_al * air_intensity;
                            self.air_even_ar += self.air_factor_ar;
                            self.air_odd_ar -= self.air_factor_ar;
                            self.air_factor_ar = self.air_even_ar * air_intensity;
                        } else {
                            self.air_odd_al += self.air_factor_al;
                            self.air_even_al -= self.air_factor_al;
                            self.air_factor_al = self.air_odd_al * air_intensity;
                            self.air_odd_ar += self.air_factor_ar;
                            self.air_even_ar -= self.air_factor_ar;
                            self.air_factor_ar = self.air_odd_ar * air_intensity;
                        }
                        self.air_odd_al = (self.air_odd_al
                            - (self.air_odd_al - self.air_even_al) / 256.0)
                            / air_q;
                        self.air_even_al = (self.air_even_al
                            - (self.air_even_al - self.air_odd_al) / 256.0)
                            / air_q;
                        self.air_prev_al = input_sample_l;
                        correction_l += self.air_factor_al;
                        self.air_odd_ar = (self.air_odd_ar
                            - (self.air_odd_ar - self.air_even_ar) / 256.0)
                            / air_q;
                        self.air_even_ar = (self.air_even_ar
                            - (self.air_even_ar - self.air_odd_ar) / 256.0)
                            / air_q;
                        self.air_prev_ar = input_sample_r;
                        correction_r += self.air_factor_ar;
                        self.flip_a = !self.flip_a;
                    } else {
                        self.air_factor_bl = self.air_prev_bl - input_sample_l;
                        self.air_factor_br = self.air_prev_br - input_sample_r;
                        if self.flip_b {
                            self.air_even_bl += self.air_factor_bl;
                            self.air_odd_bl -= self.air_factor_bl;
                            self.air_factor_bl = self.air_even_bl * air_intensity;
                            self.air_even_br += self.air_factor_br;
                            self.air_odd_br -= self.air_factor_br;
                            self.air_factor_br = self.air_even_br * air_intensity;
                        } else {
                            self.air_odd_bl += self.air_factor_bl;
                            self.air_even_bl -= self.air_factor_bl;
                            self.air_factor_bl = self.air_odd_bl * air_intensity;
                            self.air_odd_br += self.air_factor_br;
                            self.air_even_br -= self.air_factor_br;
                            self.air_factor_br = self.air_odd_br * air_intensity;
                        }
                        self.air_odd_bl = (self.air_odd_bl
                            - (self.air_odd_bl - self.air_even_bl) / 256.0)
                            / air_q;
                        self.air_even_bl = (self.air_even_bl
                            - (self.air_even_bl - self.air_odd_bl) / 256.0)
                            / air_q;
                        self.air_prev_bl = input_sample_l;
                        correction_l += self.air_factor_bl;
                        self.air_odd_br = (self.air_odd_br
                            - (self.air_odd_br - self.air_even_br) / 256.0)
                            / air_q;
                        self.air_even_br = (self.air_even_br
                            - (self.air_even_br - self.air_odd_br) / 256.0)
                            / air_q;
                        self.air_prev_br = input_sample_r;
                        correction_r += self.air_factor_br;
                        self.flip_b = !self.flip_b;
                    }
                }
                correction_l *= intensity;
                correction_l -= 1.0;
                let mut bridgerectifier = f64::abs(correction_l);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if correction_l > 0.0 {
                    correction_l = bridgerectifier;
                } else {
                    correction_l = -bridgerectifier;
                }
                correction_l += self.postsine;
                correction_l /= intensity;
                correction_r *= intensity;
                correction_r -= 1.0;
                bridgerectifier = f64::abs(correction_r);
                if bridgerectifier > 1.57079633 {
                    bridgerectifier = 1.57079633;
                }
                bridgerectifier = f64::sin(bridgerectifier);
                if correction_r > 0.0 {
                    correction_r = bridgerectifier;
                } else {
                    correction_r = -bridgerectifier;
                }
                correction_r += self.postsine;
                correction_r /= intensity;
                input_sample_l = correction_l * 4.0 * mix;
                input_sample_r = correction_r * 4.0 * mix;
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
            {
                let selector = cycle_end;
                let mut active = false;
                active |= selector == 4;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[7]) * 0.5;
                    self.last_ref_l[7] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[7]) * 0.5;
                    self.last_ref_r[7] = self.last_ref_r[8];
                }
                active |= selector == 3;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[6]) * 0.5;
                    self.last_ref_l[6] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[6]) * 0.5;
                    self.last_ref_r[6] = self.last_ref_r[8];
                }
                active |= selector == 2;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[5]) * 0.5;
                    self.last_ref_l[5] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[5]) * 0.5;
                    self.last_ref_r[5] = self.last_ref_r[8];
                }
            }
            if drymix < 1.0 {
                dry_sample_l *= drymix;
                dry_sample_r *= drymix;
            }
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
