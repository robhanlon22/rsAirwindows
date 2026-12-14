//! StereoEnsemble · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "StereoEnsemble",
    "rssten",
    &[Parameter::new("Depth", 0.5), Parameter::new("FXlevel", 1.0)],
);

#[derive(Debug)]
struct State {
    d_a: Box<[f64]>,
    d_b: Box<[f64]>,
    d_c: Box<[f64]>,
    d_d: Box<[f64]>,
    d_e: Box<[f64]>,
    d_f: Box<[f64]>,
    d_g: Box<[f64]>,
    d_h: Box<[f64]>,
    d_i: Box<[f64]>,
    d_j: Box<[f64]>,
    d_k: Box<[f64]>,
    d_l: Box<[f64]>,
    level_a: f64,
    level_b: f64,
    level_c: f64,
    level_d: f64,
    level_e: f64,
    level_f: f64,
    level_g: f64,
    level_h: f64,
    level_i: f64,
    level_j: f64,
    level_k: f64,
    level_l: f64,
    dry_l: f64,
    dry_r: f64,
    one_a: i32,
    maxdelay_a: i32,
    one_b: i32,
    maxdelay_b: i32,
    one_c: i32,
    maxdelay_c: i32,
    one_d: i32,
    maxdelay_d: i32,
    one_e: i32,
    maxdelay_e: i32,
    one_f: i32,
    maxdelay_f: i32,
    one_g: i32,
    maxdelay_g: i32,
    one_h: i32,
    maxdelay_h: i32,
    one_i: i32,
    maxdelay_i: i32,
    one_j: i32,
    maxdelay_j: i32,
    one_k: i32,
    maxdelay_k: i32,
    one_l: i32,
    maxdelay_l: i32,
    last_ref_l: [f64; 7],
    last_ref_r: [f64; 7],
    cycle: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_a: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_a), 0.0, 7491),
            d_b: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_b), 0.0, 7533),
            d_c: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_c), 0.0, 5789),
            d_d: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_d), 0.0, 5747),
            d_e: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_e), 0.0, 4841),
            d_f: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_f), 0.0, 4871),
            d_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_g), 0.0, 3119),
            d_h: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_h), 0.0, 3089),
            d_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_i), 0.0, 2213),
            d_j: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_j), 0.0, 2223),
            d_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_k), 0.0, 1337),
            d_l: crate::buffer(old.map(|s| &mut s.d_l), 0.0, 1331),
            level_a: 0.75,
            level_b: 0.15,
            level_c: 0.15,
            level_d: 0.75,
            level_e: 0.63,
            level_f: 0.27,
            level_g: 0.27,
            level_h: 0.63,
            level_i: 0.48,
            level_j: 0.32,
            level_k: 0.32,
            level_l: 0.48,
            dry_l: 0.0,
            dry_r: 0.0,
            one_a: 1,
            maxdelay_a: 0,
            one_b: 1,
            maxdelay_b: 0,
            one_c: 1,
            maxdelay_c: 0,
            one_d: 1,
            maxdelay_d: 0,
            one_e: 1,
            maxdelay_e: 0,
            one_f: 1,
            maxdelay_f: 0,
            one_g: 1,
            maxdelay_g: 0,
            one_h: 1,
            maxdelay_h: 0,
            one_i: 1,
            maxdelay_i: 0,
            one_j: 1,
            maxdelay_j: 0,
            one_k: 1,
            maxdelay_k: 0,
            one_l: 1,
            maxdelay_l: 0,
            last_ref_l: [0.0; 7],
            last_ref_r: [0.0; 7],
            cycle: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_depth, control_f_xlevel] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let delayfactor: f64 = 0.66 + f64::from(control_depth) / 3.0;
        let outlevel = f64::from(control_f_xlevel);
        self.dry_l = 1.0 - outlevel * 0.65;
        self.dry_r = 1.0 - outlevel * 0.65;
        self.maxdelay_a = (7481.0 * delayfactor) as i32;
        self.maxdelay_b = (7523.0 * delayfactor) as i32;
        self.maxdelay_c = (5779.0 * delayfactor) as i32;
        self.maxdelay_d = (5737.0 * delayfactor) as i32;
        self.maxdelay_e = (4831.0 * delayfactor) as i32;
        self.maxdelay_f = (4861.0 * delayfactor) as i32;
        self.maxdelay_g = (3109.0 * delayfactor) as i32;
        self.maxdelay_h = (3079.0 * delayfactor) as i32;
        self.maxdelay_i = (2203.0 * delayfactor) as i32;
        self.maxdelay_j = (2213.0 * delayfactor) as i32;
        self.maxdelay_k = (1327.0 * delayfactor) as i32;
        self.maxdelay_l = (1321.0 * delayfactor) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.cycle += 1;
            if self.cycle == cycle_end {
                let dry_sample_l: f64 = input_sample_l;
                let dry_sample_r: f64 = input_sample_r;
                let mut out_l: f64 = 0.0;
                let mut out_r: f64 = 0.0;
                let mut temp: f64;
                self.d_a[self.one_a as usize] = input_sample_l;
                self.one_a -= 1;
                if self.one_a < 0 || self.one_a > self.maxdelay_a {
                    self.one_a = self.maxdelay_a;
                }
                temp = self.d_a[self.one_a as usize];
                out_l += temp * self.level_a;
                self.d_b[self.one_b as usize] = input_sample_r;
                self.one_b -= 1;
                if self.one_b < 0 || self.one_b > self.maxdelay_b {
                    self.one_b = self.maxdelay_b;
                }
                temp += self.d_b[self.one_b as usize];
                out_r += temp * self.level_b;
                self.d_c[self.one_c as usize] = input_sample_l;
                self.one_c -= 1;
                if self.one_c < 0 || self.one_c > self.maxdelay_c {
                    self.one_c = self.maxdelay_c;
                }
                temp = self.d_c[self.one_c as usize];
                out_l += temp * self.level_c;
                self.d_d[self.one_d as usize] = input_sample_r;
                self.one_d -= 1;
                if self.one_d < 0 || self.one_d > self.maxdelay_d {
                    self.one_d = self.maxdelay_d;
                }
                temp += self.d_d[self.one_d as usize];
                out_r += temp * self.level_d;
                self.d_e[self.one_e as usize] = input_sample_l;
                self.one_e -= 1;
                if self.one_e < 0 || self.one_e > self.maxdelay_e {
                    self.one_e = self.maxdelay_e;
                }
                temp = self.d_e[self.one_e as usize];
                out_l += temp * self.level_e;
                self.d_f[self.one_f as usize] = input_sample_r;
                self.one_f -= 1;
                if self.one_f < 0 || self.one_f > self.maxdelay_f {
                    self.one_f = self.maxdelay_f;
                }
                temp += self.d_f[self.one_f as usize];
                out_r += temp * self.level_f;
                self.d_g[self.one_g as usize] = input_sample_l;
                self.one_g -= 1;
                if self.one_g < 0 || self.one_g > self.maxdelay_g {
                    self.one_g = self.maxdelay_g;
                }
                temp = self.d_g[self.one_g as usize];
                out_l += temp * self.level_g;
                self.d_h[self.one_h as usize] = input_sample_r;
                self.one_h -= 1;
                if self.one_h < 0 || self.one_h > self.maxdelay_h {
                    self.one_h = self.maxdelay_h;
                }
                temp += self.d_h[self.one_h as usize];
                out_r += temp * self.level_h;
                self.d_i[self.one_i as usize] = input_sample_l;
                self.one_i -= 1;
                if self.one_i < 0 || self.one_i > self.maxdelay_i {
                    self.one_i = self.maxdelay_i;
                }
                temp = self.d_i[self.one_i as usize];
                out_l += temp * self.level_i;
                self.d_j[self.one_j as usize] = input_sample_r;
                self.one_j -= 1;
                if self.one_j < 0 || self.one_j > self.maxdelay_j {
                    self.one_j = self.maxdelay_j;
                }
                temp += self.d_j[self.one_j as usize];
                out_r += temp * self.level_j;
                self.d_k[self.one_k as usize] = input_sample_l;
                self.one_k -= 1;
                if self.one_k < 0 || self.one_k > self.maxdelay_k {
                    self.one_k = self.maxdelay_k;
                }
                temp = self.d_k[self.one_k as usize];
                out_l += temp * self.level_k;
                self.d_l[self.one_l as usize] = input_sample_r;
                self.one_l -= 1;
                if self.one_l < 0 || self.one_l > self.maxdelay_l {
                    self.one_l = self.maxdelay_l;
                }
                temp += self.d_l[self.one_l as usize];
                out_r += temp * self.level_l;
                input_sample_l = out_l * outlevel + dry_sample_l * self.dry_l;
                input_sample_r = out_r * outlevel + dry_sample_r * self.dry_r;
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
