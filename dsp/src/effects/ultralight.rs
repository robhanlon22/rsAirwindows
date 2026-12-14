//! Ultralight · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ultralight",
    "rsultl",
    &[
        Parameter::new("RT60", 0.65).curve(|x| (x * 9.99).trunc()),
        Parameter::new("Furnish", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("SolidWl", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("ReflcWl", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predlay", 0.54).curve(|x| (x * 64.0 * x * 64.0).trunc()),
        Parameter::new("Dry/Wet", 0.5),
        Parameter::new("Distnce", 0.0),
    ],
);

const D4_A: i32 = 92;
const D4_B: i32 = 350;
const D4_C: i32 = 926;
const D4_D: i32 = 93;
const D4_E: i32 = 78;
const D4_F: i32 = 932;
const D4_G: i32 = 936;
const D4_H: i32 = 841;
const D4_I: i32 = 933;
const D4_J: i32 = 48;
const D4_K: i32 = 867;
const D4_L: i32 = 741;
const D4_M: i32 = 119;
const D4_N: i32 = 128;
const D4_O: i32 = 217;
const D4_P: i32 = 70;
#[derive(Debug)]
struct State {
    l_z: Box<[f32]>,
    r_z: Box<[f32]>,
    c_z: i32,
    l_a: [f32; 97],
    l_b: Box<[f32]>,
    l_c: Box<[f32]>,
    l_d: [f32; 98],
    l_e: [f32; 83],
    l_f: Box<[f32]>,
    l_g: Box<[f32]>,
    l_h: Box<[f32]>,
    l_i: Box<[f32]>,
    l_j: [f32; 53],
    l_k: Box<[f32]>,
    l_l: Box<[f32]>,
    l_m: [f32; 124],
    l_n: Box<[f32]>,
    l_o: Box<[f32]>,
    l_p: [f32; 75],
    r_a: [f32; 97],
    r_b: Box<[f32]>,
    r_c: Box<[f32]>,
    r_d: [f32; 98],
    r_e: [f32; 83],
    r_f: Box<[f32]>,
    r_g: Box<[f32]>,
    r_h: Box<[f32]>,
    r_i: Box<[f32]>,
    r_j: [f32; 53],
    r_k: Box<[f32]>,
    r_l: Box<[f32]>,
    r_m: [f32; 124],
    r_n: Box<[f32]>,
    r_o: Box<[f32]>,
    r_p: [f32; 75],
    c_a: i32,
    c_b: i32,
    c_c: i32,
    c_d: i32,
    c_e: i32,
    c_f: i32,
    c_g: i32,
    c_h: i32,
    c_i: i32,
    c_j: i32,
    c_k: i32,
    c_l: i32,
    c_m: i32,
    c_n: i32,
    c_o: i32,
    c_p: i32,
    f_al: f32,
    f_bl: f32,
    f_cl: f32,
    f_dl: f32,
    fh_al: f32,
    fh_bl: f32,
    fh_cl: f32,
    fh_dl: f32,
    fl_al: f32,
    fl_bl: f32,
    fl_cl: f32,
    fl_dl: f32,
    h_al: f32,
    h_bl: f32,
    h_cl: f32,
    h_dl: f32,
    h_el: f32,
    f_ar: f32,
    f_br: f32,
    f_cr: f32,
    f_dr: f32,
    fh_ar: f32,
    fh_br: f32,
    fh_cr: f32,
    fh_dr: f32,
    fl_ar: f32,
    fl_br: f32,
    fl_cr: f32,
    fl_dr: f32,
    h_ar: f32,
    h_br: f32,
    h_cr: f32,
    h_dr: f32,
    h_er: f32,
    first_dry_l: f32,
    first_avg_l: f32,
    ls_a: f32,
    ls_b: f32,
    ls_c: f32,
    ls_d: f32,
    ls_e: f32,
    ls_f: f32,
    ls_g: f32,
    ls_h: f32,
    ls_i: f32,
    ls_j: f32,
    ls_k: f32,
    ls_l: f32,
    ls_m: f32,
    ls_n: f32,
    ls_o: f32,
    ls_p: f32,
    ls_q: f32,
    ls_r: f32,
    ls_s: f32,
    ls_t: f32,
    ls_u: f32,
    ls_v: f32,
    ls_w: f32,
    ls_x: f32,
    ls_y: f32,
    ls_z: f32,
    lsa: f32,
    lsb: f32,
    lsc: f32,
    lsd: f32,
    lse: f32,
    lsf: f32,
    lsg: f32,
    lsh: f32,
    lsi: f32,
    lsj: f32,
    lsk: f32,
    lsl: f32,
    lsm: f32,
    lsn: f32,
    lso: f32,
    lsp: f32,
    lsq: f32,
    lsr: f32,
    lss: f32,
    lst: f32,
    lsu: f32,
    lsv: f32,
    lsw: f32,
    lsx: f32,
    lsy: f32,
    lsz: f32,
    first_dry_r: f32,
    first_avg_r: f32,
    rs_a: f32,
    rs_b: f32,
    rs_c: f32,
    rs_d: f32,
    rs_e: f32,
    rs_f: f32,
    rs_g: f32,
    rs_h: f32,
    rs_i: f32,
    rs_j: f32,
    rs_k: f32,
    rs_l: f32,
    rs_m: f32,
    rs_n: f32,
    rs_o: f32,
    rs_p: f32,
    rs_q: f32,
    rs_r: f32,
    rs_s: f32,
    rs_t: f32,
    rs_u: f32,
    rs_v: f32,
    rs_w: f32,
    rs_x: f32,
    rs_y: f32,
    rs_z: f32,
    rsa: f32,
    rsb: f32,
    rsc: f32,
    rsd: f32,
    rse: f32,
    rsf: f32,
    rsg: f32,
    rsh: f32,
    rsi: f32,
    rsj: f32,
    rsk: f32,
    rsl: f32,
    rsm: f32,
    rsn: f32,
    rso: f32,
    rsp: f32,
    rsq: f32,
    rsr: f32,
    rss: f32,
    rst: f32,
    rsu: f32,
    rsv: f32,
    rsw: f32,
    rsx: f32,
    rsy: f32,
    rsz: f32,
    prev_distance: i32,
    point_cycle: f32,
    point_al: f32,
    point_bl: f32,
    point_ar: f32,
    point_br: f32,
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
            l_z: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_z), 0.0, 4102),
            r_z: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_z), 0.0, 4102),
            c_z: 1,
            l_a: [0.0; 97],
            l_b: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_b), 0.0, 355),
            l_c: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_c), 0.0, 931),
            l_d: [0.0; 98],
            l_e: [0.0; 83],
            l_f: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_f), 0.0, 937),
            l_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_g), 0.0, 941),
            l_h: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_h), 0.0, 846),
            l_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_i), 0.0, 938),
            l_j: [0.0; 53],
            l_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_k), 0.0, 872),
            l_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_l), 0.0, 746),
            l_m: [0.0; 124],
            l_n: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_n), 0.0, 133),
            l_o: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_o), 0.0, 222),
            l_p: [0.0; 75],
            r_a: [0.0; 97],
            r_b: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_b), 0.0, 355),
            r_c: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_c), 0.0, 931),
            r_d: [0.0; 98],
            r_e: [0.0; 83],
            r_f: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_f), 0.0, 937),
            r_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_g), 0.0, 941),
            r_h: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_h), 0.0, 846),
            r_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_i), 0.0, 938),
            r_j: [0.0; 53],
            r_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_k), 0.0, 872),
            r_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_l), 0.0, 746),
            r_m: [0.0; 124],
            r_n: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_n), 0.0, 133),
            r_o: crate::buffer(old.map(|s| &mut s.r_o), 0.0, 222),
            r_p: [0.0; 75],
            c_a: 1,
            c_b: 1,
            c_c: 1,
            c_d: 1,
            c_e: 1,
            c_f: 1,
            c_g: 1,
            c_h: 1,
            c_i: 1,
            c_j: 1,
            c_k: 1,
            c_l: 1,
            c_m: 1,
            c_n: 1,
            c_o: 1,
            c_p: 1,
            f_al: 0.0,
            f_bl: 0.0,
            f_cl: 0.0,
            f_dl: 0.0,
            fh_al: 0.0,
            fh_bl: 0.0,
            fh_cl: 0.0,
            fh_dl: 0.0,
            fl_al: 0.0,
            fl_bl: 0.0,
            fl_cl: 0.0,
            fl_dl: 0.0,
            h_al: 0.0,
            h_bl: 0.0,
            h_cl: 0.0,
            h_dl: 0.0,
            h_el: 0.0,
            f_ar: 0.0,
            f_br: 0.0,
            f_cr: 0.0,
            f_dr: 0.0,
            fh_ar: 0.0,
            fh_br: 0.0,
            fh_cr: 0.0,
            fh_dr: 0.0,
            fl_ar: 0.0,
            fl_br: 0.0,
            fl_cr: 0.0,
            fl_dr: 0.0,
            h_ar: 0.0,
            h_br: 0.0,
            h_cr: 0.0,
            h_dr: 0.0,
            h_er: 0.0,
            first_dry_l: 0.0,
            first_avg_l: 0.0,
            ls_a: 0.0,
            ls_b: 0.0,
            ls_c: 0.0,
            ls_d: 0.0,
            ls_e: 0.0,
            ls_f: 0.0,
            ls_g: 0.0,
            ls_h: 0.0,
            ls_i: 0.0,
            ls_j: 0.0,
            ls_k: 0.0,
            ls_l: 0.0,
            ls_m: 0.0,
            ls_n: 0.0,
            ls_o: 0.0,
            ls_p: 0.0,
            ls_q: 0.0,
            ls_r: 0.0,
            ls_s: 0.0,
            ls_t: 0.0,
            ls_u: 0.0,
            ls_v: 0.0,
            ls_w: 0.0,
            ls_x: 0.0,
            ls_y: 0.0,
            ls_z: 0.0,
            lsa: 0.0,
            lsb: 0.0,
            lsc: 0.0,
            lsd: 0.0,
            lse: 0.0,
            lsf: 0.0,
            lsg: 0.0,
            lsh: 0.0,
            lsi: 0.0,
            lsj: 0.0,
            lsk: 0.0,
            lsl: 0.0,
            lsm: 0.0,
            lsn: 0.0,
            lso: 0.0,
            lsp: 0.0,
            lsq: 0.0,
            lsr: 0.0,
            lss: 0.0,
            lst: 0.0,
            lsu: 0.0,
            lsv: 0.0,
            lsw: 0.0,
            lsx: 0.0,
            lsy: 0.0,
            lsz: 0.0,
            first_dry_r: 0.0,
            first_avg_r: 0.0,
            rs_a: 0.0,
            rs_b: 0.0,
            rs_c: 0.0,
            rs_d: 0.0,
            rs_e: 0.0,
            rs_f: 0.0,
            rs_g: 0.0,
            rs_h: 0.0,
            rs_i: 0.0,
            rs_j: 0.0,
            rs_k: 0.0,
            rs_l: 0.0,
            rs_m: 0.0,
            rs_n: 0.0,
            rs_o: 0.0,
            rs_p: 0.0,
            rs_q: 0.0,
            rs_r: 0.0,
            rs_s: 0.0,
            rs_t: 0.0,
            rs_u: 0.0,
            rs_v: 0.0,
            rs_w: 0.0,
            rs_x: 0.0,
            rs_y: 0.0,
            rs_z: 0.0,
            rsa: 0.0,
            rsb: 0.0,
            rsc: 0.0,
            rsd: 0.0,
            rse: 0.0,
            rsf: 0.0,
            rsg: 0.0,
            rsh: 0.0,
            rsi: 0.0,
            rsj: 0.0,
            rsk: 0.0,
            rsl: 0.0,
            rsm: 0.0,
            rsn: 0.0,
            rso: 0.0,
            rsp: 0.0,
            rsq: 0.0,
            rsr: 0.0,
            rss: 0.0,
            rst: 0.0,
            rsu: 0.0,
            rsv: 0.0,
            rsw: 0.0,
            rsx: 0.0,
            rsy: 0.0,
            rsz: 0.0,
            prev_distance: 0,
            point_cycle: 0.0,
            point_al: 0.0,
            point_bl: 0.0,
            point_ar: 0.0,
            point_br: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<7> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_rt60 = params[0];
        let control_furnish = params[1];
        let control_solid_wl = params[2];
        let control_reflc_wl = params[3];
        let control_predlay = params[4];
        let control_dry_wet = params[5];
        let control_distnce = params[6];
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let point_derez: f32 = (f64::from(1.0f32) / overallscale) as f32;
        let rt_sixty: f32 =
            0.0625f32 - ((f64::from(control_rt60) * 9.99) as i32) as f32 * 0.003_125_f32;
        let furnish: i32 = 4 - (f64::from(control_furnish) * 4.99) as i32;
        let wall_dns: i32 = (f64::from(control_solid_wl) * 4.99) as i32;
        let reflect: i32 = (f64::from(control_reflc_wl) * 4.99) as i32;
        let pre_dlay: i32 =
            (f64::from(control_predlay) * 64.0 * (f64::from(control_predlay) * 64.0)) as i32;
        let wet = f64::from(control_dry_wet);
        let mut distance: f32 =
            f64::powf(f64::from(control_distnce * 7.28_f32), f64::from(2.0f32)) as f32;
        let distance_steps: i32 = distance as i32;
        distance -= distance_steps as f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.point_cycle += point_derez;
            if f64::from(self.point_cycle) > 0.9999999 {
                let dry_sample_l: f64 = input_sample_l;
                let dry_sample_r: f64 = input_sample_r;
                self.l_z[self.c_z as usize] = input_sample_l as f32;
                self.r_z[self.c_z as usize] = input_sample_r as f32;
                self.c_z += 1;
                if self.c_z < 0 || self.c_z > pre_dlay {
                    self.c_z = 0;
                }
                input_sample_l = f64::from(
                    self.l_z[(self.c_z - (if self.c_z > pre_dlay { pre_dlay + 1 } else { 0 }))
                        as usize],
                );
                input_sample_r = f64::from(
                    self.r_z[(self.c_z - (if self.c_z > pre_dlay { pre_dlay + 1 } else { 0 }))
                        as usize],
                );
                if furnish < 4 {
                    self.h_al = (input_sample_l
                        - f64::from(
                            self.l_a[(self.c_a + 1
                                - (if self.c_a + 1 > D4_A { D4_A + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_al += self.f_al * rt_sixty;
                    self.l_a[self.c_a as usize] = self.h_al;
                    self.h_al = (f64::from(self.h_al) * (0.5)) as f32;
                    self.h_ar = (input_sample_r
                        - f64::from(
                            self.r_a[(self.c_a + 1
                                - (if self.c_a + 1 > D4_A { D4_A + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_ar += self.f_ar * rt_sixty;
                    self.r_a[self.c_a as usize] = self.h_ar;
                    self.h_ar = (f64::from(self.h_ar) * (0.5)) as f32;
                    self.c_a += 1;
                    if self.c_a > D4_A {
                        self.c_a = 0;
                    }
                    self.h_al += self.l_a[self.c_a as usize];
                    self.h_ar += self.r_a[self.c_a as usize];
                } else {
                    self.l_a[self.c_a as usize] =
                        (input_sample_l + f64::from(self.f_al * rt_sixty)) as f32;
                    self.r_a[self.c_a as usize] =
                        (input_sample_r + f64::from(self.f_ar * rt_sixty)) as f32;
                    self.c_a += 1;
                    if self.c_a > D4_A {
                        self.c_a = 0;
                    }
                    self.h_al = self.l_a[self.c_a as usize];
                    self.h_ar = self.r_a[self.c_a as usize];
                }
                if furnish < 3 {
                    self.h_bl = (input_sample_l
                        - f64::from(
                            self.l_b[(self.c_b + 1
                                - (if self.c_b + 1 > D4_B { D4_B + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_bl += self.f_bl * rt_sixty;
                    self.l_b[self.c_b as usize] = self.h_bl;
                    self.h_bl = (f64::from(self.h_bl) * (0.5)) as f32;
                    self.h_br = (input_sample_r
                        - f64::from(
                            self.r_b[(self.c_b + 1
                                - (if self.c_b + 1 > D4_B { D4_B + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_br += self.f_br * rt_sixty;
                    self.r_b[self.c_b as usize] = self.h_br;
                    self.h_br = (f64::from(self.h_br) * (0.5)) as f32;
                    self.c_b += 1;
                    if self.c_b > D4_B {
                        self.c_b = 0;
                    }
                    self.h_bl += self.l_b[self.c_b as usize];
                    self.h_br += self.r_b[self.c_b as usize];
                } else {
                    self.l_b[self.c_b as usize] =
                        (input_sample_l + f64::from(self.f_bl * rt_sixty)) as f32;
                    self.r_b[self.c_b as usize] =
                        (input_sample_r + f64::from(self.f_br * rt_sixty)) as f32;
                    self.c_b += 1;
                    if self.c_b > D4_B {
                        self.c_b = 0;
                    }
                    self.h_bl = self.l_b[self.c_b as usize];
                    self.h_br = self.r_b[self.c_b as usize];
                }
                if furnish < 2 {
                    self.h_cl = (input_sample_l
                        - f64::from(
                            self.l_c[(self.c_c + 1
                                - (if self.c_c + 1 > D4_C { D4_C + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_cl += self.f_cl * rt_sixty;
                    self.l_c[self.c_c as usize] = self.h_cl;
                    self.h_cl = (f64::from(self.h_cl) * (0.5)) as f32;
                    self.h_cr = (input_sample_r
                        - f64::from(
                            self.r_c[(self.c_c + 1
                                - (if self.c_c + 1 > D4_C { D4_C + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_cr += self.f_cr * rt_sixty;
                    self.r_c[self.c_c as usize] = self.h_cr;
                    self.h_cr = (f64::from(self.h_cr) * (0.5)) as f32;
                    self.c_c += 1;
                    if self.c_c > D4_C {
                        self.c_c = 0;
                    }
                    self.h_cl += self.l_c[self.c_c as usize];
                    self.h_cr += self.r_c[self.c_c as usize];
                } else {
                    self.l_c[self.c_c as usize] =
                        (input_sample_l + f64::from(self.f_cl * rt_sixty)) as f32;
                    self.r_c[self.c_c as usize] =
                        (input_sample_r + f64::from(self.f_cr * rt_sixty)) as f32;
                    self.c_c += 1;
                    if self.c_c > D4_C {
                        self.c_c = 0;
                    }
                    self.h_cl = self.l_c[self.c_c as usize];
                    self.h_cr = self.r_c[self.c_c as usize];
                }
                if furnish < 1 {
                    self.h_dl = (input_sample_l
                        - f64::from(
                            self.l_d[(self.c_d + 1
                                - (if self.c_d + 1 > D4_D { D4_D + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_dl += self.f_dl * rt_sixty;
                    self.l_d[self.c_d as usize] = self.h_dl;
                    self.h_dl = (f64::from(self.h_dl) * (0.5)) as f32;
                    self.h_dr = (input_sample_r
                        - f64::from(
                            self.r_d[(self.c_d + 1
                                - (if self.c_d + 1 > D4_D { D4_D + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_dr += self.f_dr * rt_sixty;
                    self.r_d[self.c_d as usize] = self.h_dr;
                    self.h_dr = (f64::from(self.h_dr) * (0.5)) as f32;
                    self.c_d += 1;
                    if self.c_d > D4_D {
                        self.c_d = 0;
                    }
                    self.h_dl += self.l_d[self.c_d as usize];
                    self.h_dr += self.r_d[self.c_d as usize];
                } else {
                    self.l_d[self.c_d as usize] =
                        (input_sample_l + f64::from(self.f_dl * rt_sixty)) as f32;
                    self.r_d[self.c_d as usize] =
                        (input_sample_r + f64::from(self.f_dr * rt_sixty)) as f32;
                    self.c_d += 1;
                    if self.c_d > D4_D {
                        self.c_d = 0;
                    }
                    self.h_dl = self.l_d[self.c_d as usize];
                    self.h_dr = self.r_d[self.c_d as usize];
                }
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.l_e[self.c_e as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_f[self.c_f as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_g[self.c_g as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_h[self.c_h as usize] = self.h_dl * 2.0f32 + self.h_el;
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.r_e[self.c_e as usize] = self.h_ar * 2.0f32 + self.h_er;
                self.r_f[self.c_f as usize] = self.h_br * 2.0f32 + self.h_er;
                self.r_g[self.c_g as usize] = self.h_cr * 2.0f32 + self.h_er;
                self.r_h[self.c_h as usize] = self.h_dr * 2.0f32 + self.h_er;
                self.c_e += 1;
                self.c_f += 1;
                self.c_g += 1;
                self.c_h += 1;
                if self.c_e > D4_E {
                    self.c_e = 0;
                }
                if self.c_f > D4_F {
                    self.c_f = 0;
                }
                if self.c_g > D4_G {
                    self.c_g = 0;
                }
                if self.c_h > D4_H {
                    self.c_h = 0;
                }
                self.h_al = self.l_e[self.c_e as usize];
                self.h_bl = self.l_f[self.c_f as usize];
                self.h_cl = self.l_g[self.c_g as usize];
                self.h_dl = self.l_h[self.c_h as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.l_i[self.c_i as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_j[self.c_j as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_k[self.c_k as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_l[self.c_l as usize] = self.h_dl * 2.0f32 + self.h_el;
                self.h_ar = self.r_e[self.c_e as usize];
                self.h_br = self.r_f[self.c_f as usize];
                self.h_cr = self.r_g[self.c_g as usize];
                self.h_dr = self.r_h[self.c_h as usize];
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.r_i[self.c_i as usize] = self.h_ar * 2.0f32 + self.h_er;
                self.r_j[self.c_j as usize] = self.h_br * 2.0f32 + self.h_er;
                self.r_k[self.c_k as usize] = self.h_cr * 2.0f32 + self.h_er;
                self.r_l[self.c_l as usize] = self.h_dr * 2.0f32 + self.h_er;
                self.c_i += 1;
                self.c_j += 1;
                self.c_k += 1;
                self.c_l += 1;
                if self.c_i > D4_I {
                    self.c_i = 0;
                }
                if self.c_j > D4_J {
                    self.c_j = 0;
                }
                if self.c_k > D4_K {
                    self.c_k = 0;
                }
                if self.c_l > D4_L {
                    self.c_l = 0;
                }
                self.h_al = self.l_i[self.c_i as usize];
                self.h_bl = self.l_j[self.c_j as usize];
                self.h_cl = self.l_k[self.c_k as usize];
                self.h_dl = self.l_l[self.c_l as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.l_m[self.c_m as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_n[self.c_n as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_o[self.c_o as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_p[self.c_p as usize] = self.h_dl * 2.0f32 + self.h_el;
                self.h_ar = self.r_i[self.c_i as usize];
                self.h_br = self.r_j[self.c_j as usize];
                self.h_cr = self.r_k[self.c_k as usize];
                self.h_dr = self.r_l[self.c_l as usize];
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.r_m[self.c_m as usize] = self.h_ar * 2.0f32 + self.h_er;
                self.r_n[self.c_n as usize] = self.h_br * 2.0f32 + self.h_er;
                self.r_o[self.c_o as usize] = self.h_cr * 2.0f32 + self.h_er;
                self.r_p[self.c_p as usize] = self.h_dr * 2.0f32 + self.h_er;
                self.c_m += 1;
                self.c_n += 1;
                self.c_o += 1;
                self.c_p += 1;
                if self.c_m > D4_M {
                    self.c_m = 0;
                }
                if self.c_n > D4_N {
                    self.c_n = 0;
                }
                if self.c_o > D4_O {
                    self.c_o = 0;
                }
                if self.c_p > D4_P {
                    self.c_p = 0;
                }
                self.h_al = self.l_m[self.c_m as usize];
                self.h_bl = self.l_n[self.c_n as usize];
                self.h_cl = self.l_o[self.c_o as usize];
                self.h_dl = self.l_p[self.c_p as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.f_al = self.h_al * 2.0f32 + self.h_el;
                self.f_bl = self.h_bl * 2.0f32 + self.h_el;
                self.f_cl = self.h_cl * 2.0f32 + self.h_el;
                self.f_dl = self.h_dl * 2.0f32 + self.h_el;
                self.h_ar = self.r_m[self.c_m as usize];
                self.h_br = self.r_n[self.c_n as usize];
                self.h_cr = self.r_o[self.c_o as usize];
                self.h_dr = self.r_p[self.c_p as usize];
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.f_ar = self.h_ar * 2.0f32 + self.h_er;
                self.f_br = self.h_br * 2.0f32 + self.h_er;
                self.f_cr = self.h_cr * 2.0f32 + self.h_er;
                self.f_dr = self.h_dr * 2.0f32 + self.h_er;
                {
                    let selector = reflect;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.f_al = (self.f_al + self.fl_al) * 0.5f32;
                        self.fl_al = self.f_al;
                        self.f_ar = (self.f_ar + self.fl_ar) * 0.5f32;
                        self.fl_ar = self.f_ar;
                    }
                    active |= selector == 1;
                    if active {
                        self.f_bl = (self.f_bl + self.fl_bl) * 0.5f32;
                        self.fl_bl = self.f_bl;
                        self.f_br = (self.f_br + self.fl_br) * 0.5f32;
                        self.fl_br = self.f_br;
                    }
                    active |= selector == 2;
                    if active {
                        self.f_cl = (self.f_cl + self.fl_cl) * 0.5f32;
                        self.fl_cl = self.f_cl;
                        self.f_cr = (self.f_cr + self.fl_cr) * 0.5f32;
                        self.fl_cr = self.f_cr;
                    }
                    active |= selector == 3;
                    if active {
                        self.f_dl = (self.f_dl + self.fl_dl) * 0.5f32;
                        self.fl_dl = self.f_dl;
                        self.f_dr = (self.f_dr + self.fl_dr) * 0.5f32;
                        self.fl_dr = self.f_dr;
                    }
                }
                {
                    let selector = wall_dns;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.fh_al *= 0.5f32;
                        self.f_al -= self.fh_al * 0.0625f32;
                        self.fh_al += self.f_al;
                        self.fh_ar *= 0.5f32;
                        self.f_ar -= self.fh_ar * 0.0625f32;
                        self.fh_ar += self.f_ar;
                    }
                    active |= selector == 1;
                    if active {
                        self.fh_bl *= 0.5f32;
                        self.f_bl -= self.fh_bl * 0.0625f32;
                        self.fh_bl += self.f_bl;
                        self.fh_br *= 0.5f32;
                        self.f_br -= self.fh_br * 0.0625f32;
                        self.fh_br += self.f_br;
                    }
                    active |= selector == 2;
                    if active {
                        self.fh_cl *= 0.5f32;
                        self.f_cl -= self.fh_cl * 0.0625f32;
                        self.fh_cl += self.f_cl;
                        self.fh_cr *= 0.5f32;
                        self.f_cr -= self.fh_cr * 0.0625f32;
                        self.fh_cr += self.f_cr;
                    }
                    active |= selector == 3;
                    if active {
                        self.fh_dl *= 0.5f32;
                        self.f_dl -= self.fh_dl * 0.0625f32;
                        self.fh_dl += self.f_dl;
                        self.fh_dr *= 0.5f32;
                        self.f_dr -= self.fh_dr * 0.0625f32;
                        self.fh_dr += self.f_dr;
                    }
                }
                input_sample_l = f64::from(self.h_al + self.h_bl + self.h_cl + self.h_dl) * 0.0625;
                input_sample_r = f64::from(self.h_ar + self.h_br + self.h_cr + self.h_dr) * 0.0625;
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
                self.first_dry_l = input_sample_l as f32;
                input_sample_l += f64::from(self.first_avg_l);
                input_sample_l *= f64::from(0.5f32);
                self.first_avg_l = input_sample_l as f32;
                input_sample_l = f64::from(self.first_dry_l * (1.0f32 - distance))
                    + input_sample_l * f64::from(distance);
                if self.prev_distance < distance_steps {
                    {
                        let selector = self.prev_distance;
                        let mut active = false;
                        active |= selector == 0;
                        if active {
                            self.ls_a = input_sample_l as f32;
                        }
                        active |= selector == 1;
                        if active {
                            self.ls_b = input_sample_l as f32;
                        }
                        active |= selector == 2;
                        if active {
                            self.ls_c = input_sample_l as f32;
                        }
                        active |= selector == 3;
                        if active {
                            self.ls_d = input_sample_l as f32;
                        }
                        active |= selector == 4;
                        if active {
                            self.ls_e = input_sample_l as f32;
                        }
                        active |= selector == 5;
                        if active {
                            self.ls_f = input_sample_l as f32;
                        }
                        active |= selector == 6;
                        if active {
                            self.ls_g = input_sample_l as f32;
                        }
                        active |= selector == 7;
                        if active {
                            self.ls_h = input_sample_l as f32;
                        }
                        active |= selector == 8;
                        if active {
                            self.ls_i = input_sample_l as f32;
                        }
                        active |= selector == 9;
                        if active {
                            self.ls_j = input_sample_l as f32;
                        }
                        active |= selector == 10;
                        if active {
                            self.ls_k = input_sample_l as f32;
                        }
                        active |= selector == 11;
                        if active {
                            self.ls_l = input_sample_l as f32;
                        }
                        active |= selector == 12;
                        if active {
                            self.ls_m = input_sample_l as f32;
                        }
                        active |= selector == 13;
                        if active {
                            self.ls_n = input_sample_l as f32;
                        }
                        active |= selector == 14;
                        if active {
                            self.ls_o = input_sample_l as f32;
                        }
                        active |= selector == 15;
                        if active {
                            self.ls_p = input_sample_l as f32;
                        }
                        active |= selector == 16;
                        if active {
                            self.ls_q = input_sample_l as f32;
                        }
                        active |= selector == 17;
                        if active {
                            self.ls_r = input_sample_l as f32;
                        }
                        active |= selector == 18;
                        if active {
                            self.ls_s = input_sample_l as f32;
                        }
                        active |= selector == 19;
                        if active {
                            self.ls_t = input_sample_l as f32;
                        }
                        active |= selector == 20;
                        if active {
                            self.ls_u = input_sample_l as f32;
                        }
                        active |= selector == 21;
                        if active {
                            self.ls_v = input_sample_l as f32;
                        }
                        active |= selector == 22;
                        if active {
                            self.ls_w = input_sample_l as f32;
                        }
                        active |= selector == 23;
                        if active {
                            self.ls_x = input_sample_l as f32;
                        }
                        active |= selector == 24;
                        if active {
                            self.ls_y = input_sample_l as f32;
                        }
                        active |= selector == 25;
                        if active {
                            self.ls_z = input_sample_l as f32;
                        }
                        active |= selector == 26;
                        if active {
                            self.lsa = input_sample_l as f32;
                        }
                        active |= selector == 27;
                        if active {
                            self.lsb = input_sample_l as f32;
                        }
                        active |= selector == 28;
                        if active {
                            self.lsc = input_sample_l as f32;
                        }
                        active |= selector == 29;
                        if active {
                            self.lsd = input_sample_l as f32;
                        }
                        active |= selector == 30;
                        if active {
                            self.lse = input_sample_l as f32;
                        }
                        active |= selector == 31;
                        if active {
                            self.lsf = input_sample_l as f32;
                        }
                        active |= selector == 32;
                        if active {
                            self.lsg = input_sample_l as f32;
                        }
                        active |= selector == 33;
                        if active {
                            self.lsh = input_sample_l as f32;
                        }
                        active |= selector == 34;
                        if active {
                            self.lsi = input_sample_l as f32;
                        }
                        active |= selector == 35;
                        if active {
                            self.lsj = input_sample_l as f32;
                        }
                        active |= selector == 36;
                        if active {
                            self.lsk = input_sample_l as f32;
                        }
                        active |= selector == 37;
                        if active {
                            self.lsl = input_sample_l as f32;
                        }
                        active |= selector == 38;
                        if active {
                            self.lsm = input_sample_l as f32;
                        }
                        active |= selector == 39;
                        if active {
                            self.lsn = input_sample_l as f32;
                        }
                        active |= selector == 40;
                        if active {
                            self.lso = input_sample_l as f32;
                        }
                        active |= selector == 41;
                        if active {
                            self.lsp = input_sample_l as f32;
                        }
                        active |= selector == 42;
                        if active {
                            self.lsq = input_sample_l as f32;
                        }
                        active |= selector == 43;
                        if active {
                            self.lsr = input_sample_l as f32;
                        }
                        active |= selector == 44;
                        if active {
                            self.lss = input_sample_l as f32;
                        }
                        active |= selector == 45;
                        if active {
                            self.lst = input_sample_l as f32;
                        }
                        active |= selector == 46;
                        if active {
                            self.lsu = input_sample_l as f32;
                        }
                        active |= selector == 47;
                        if active {
                            self.lsv = input_sample_l as f32;
                        }
                        active |= selector == 48;
                        if active {
                            self.lsw = input_sample_l as f32;
                        }
                        active |= selector == 49;
                        if active {
                            self.lsx = input_sample_l as f32;
                        }
                        active |= selector == 50;
                        if active {
                            self.lsy = input_sample_l as f32;
                        }
                        active |= selector == 51;
                        if active {
                            self.lsz = input_sample_l as f32;
                        }
                    }
                }
                {
                    let selector = 52 - distance_steps;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        input_sample_l += f64::from(self.lsz);
                        input_sample_l *= 0.5;
                        self.lsz = input_sample_l as f32;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_l += f64::from(self.lsy);
                        input_sample_l *= 0.5;
                        self.lsy = input_sample_l as f32;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_l += f64::from(self.lsx);
                        input_sample_l *= 0.5;
                        self.lsx = input_sample_l as f32;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_l += f64::from(self.lsw);
                        input_sample_l *= 0.5;
                        self.lsw = input_sample_l as f32;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_l += f64::from(self.lsv);
                        input_sample_l *= 0.5;
                        self.lsv = input_sample_l as f32;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_l += f64::from(self.lsu);
                        input_sample_l *= 0.5;
                        self.lsu = input_sample_l as f32;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_l += f64::from(self.lst);
                        input_sample_l *= 0.5;
                        self.lst = input_sample_l as f32;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_l += f64::from(self.lss);
                        input_sample_l *= 0.5;
                        self.lss = input_sample_l as f32;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_l += f64::from(self.lsr);
                        input_sample_l *= 0.5;
                        self.lsr = input_sample_l as f32;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_l += f64::from(self.lsq);
                        input_sample_l *= 0.5;
                        self.lsq = input_sample_l as f32;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_l += f64::from(self.lsp);
                        input_sample_l *= 0.5;
                        self.lsp = input_sample_l as f32;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_l += f64::from(self.lso);
                        input_sample_l *= 0.5;
                        self.lso = input_sample_l as f32;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_l += f64::from(self.lsn);
                        input_sample_l *= 0.5;
                        self.lsn = input_sample_l as f32;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_l += f64::from(self.lsm);
                        input_sample_l *= 0.5;
                        self.lsm = input_sample_l as f32;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_l += f64::from(self.lsl);
                        input_sample_l *= 0.5;
                        self.lsl = input_sample_l as f32;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_l += f64::from(self.lsk);
                        input_sample_l *= 0.5;
                        self.lsk = input_sample_l as f32;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_l += f64::from(self.lsj);
                        input_sample_l *= 0.5;
                        self.lsj = input_sample_l as f32;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_l += f64::from(self.lsi);
                        input_sample_l *= 0.5;
                        self.lsi = input_sample_l as f32;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_l += f64::from(self.lsh);
                        input_sample_l *= 0.5;
                        self.lsh = input_sample_l as f32;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_l += f64::from(self.lsg);
                        input_sample_l *= 0.5;
                        self.lsg = input_sample_l as f32;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_l += f64::from(self.lsf);
                        input_sample_l *= 0.5;
                        self.lsf = input_sample_l as f32;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_l += f64::from(self.lse);
                        input_sample_l *= 0.5;
                        self.lse = input_sample_l as f32;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_l += f64::from(self.lsd);
                        input_sample_l *= 0.5;
                        self.lsd = input_sample_l as f32;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_l += f64::from(self.lsc);
                        input_sample_l *= 0.5;
                        self.lsc = input_sample_l as f32;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_l += f64::from(self.lsb);
                        input_sample_l *= 0.5;
                        self.lsb = input_sample_l as f32;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_l += f64::from(self.lsa);
                        input_sample_l *= 0.5;
                        self.lsa = input_sample_l as f32;
                    }
                    active |= selector == 26;
                    if active {
                        input_sample_l += f64::from(self.ls_z);
                        input_sample_l *= 0.5;
                        self.ls_z = input_sample_l as f32;
                    }
                    active |= selector == 27;
                    if active {
                        input_sample_l += f64::from(self.ls_y);
                        input_sample_l *= 0.5;
                        self.ls_y = input_sample_l as f32;
                    }
                    active |= selector == 28;
                    if active {
                        input_sample_l += f64::from(self.ls_x);
                        input_sample_l *= 0.5;
                        self.ls_x = input_sample_l as f32;
                    }
                    active |= selector == 29;
                    if active {
                        input_sample_l += f64::from(self.ls_w);
                        input_sample_l *= 0.5;
                        self.ls_w = input_sample_l as f32;
                    }
                    active |= selector == 30;
                    if active {
                        input_sample_l += f64::from(self.ls_v);
                        input_sample_l *= 0.5;
                        self.ls_v = input_sample_l as f32;
                    }
                    active |= selector == 31;
                    if active {
                        input_sample_l += f64::from(self.ls_u);
                        input_sample_l *= 0.5;
                        self.ls_u = input_sample_l as f32;
                    }
                    active |= selector == 32;
                    if active {
                        input_sample_l += f64::from(self.ls_t);
                        input_sample_l *= 0.5;
                        self.ls_t = input_sample_l as f32;
                    }
                    active |= selector == 33;
                    if active {
                        input_sample_l += f64::from(self.ls_s);
                        input_sample_l *= 0.5;
                        self.ls_s = input_sample_l as f32;
                    }
                    active |= selector == 34;
                    if active {
                        input_sample_l += f64::from(self.ls_r);
                        input_sample_l *= 0.5;
                        self.ls_r = input_sample_l as f32;
                    }
                    active |= selector == 35;
                    if active {
                        input_sample_l += f64::from(self.ls_q);
                        input_sample_l *= 0.5;
                        self.ls_q = input_sample_l as f32;
                    }
                    active |= selector == 36;
                    if active {
                        input_sample_l += f64::from(self.ls_p);
                        input_sample_l *= 0.5;
                        self.ls_p = input_sample_l as f32;
                    }
                    active |= selector == 37;
                    if active {
                        input_sample_l += f64::from(self.ls_o);
                        input_sample_l *= 0.5;
                        self.ls_o = input_sample_l as f32;
                    }
                    active |= selector == 38;
                    if active {
                        input_sample_l += f64::from(self.ls_n);
                        input_sample_l *= 0.5;
                        self.ls_n = input_sample_l as f32;
                    }
                    active |= selector == 39;
                    if active {
                        input_sample_l += f64::from(self.ls_m);
                        input_sample_l *= 0.5;
                        self.ls_m = input_sample_l as f32;
                    }
                    active |= selector == 40;
                    if active {
                        input_sample_l += f64::from(self.ls_l);
                        input_sample_l *= 0.5;
                        self.ls_l = input_sample_l as f32;
                    }
                    active |= selector == 41;
                    if active {
                        input_sample_l += f64::from(self.ls_k);
                        input_sample_l *= 0.5;
                        self.ls_k = input_sample_l as f32;
                    }
                    active |= selector == 42;
                    if active {
                        input_sample_l += f64::from(self.ls_j);
                        input_sample_l *= 0.5;
                        self.ls_j = input_sample_l as f32;
                    }
                    active |= selector == 43;
                    if active {
                        input_sample_l += f64::from(self.ls_i);
                        input_sample_l *= 0.5;
                        self.ls_i = input_sample_l as f32;
                    }
                    active |= selector == 44;
                    if active {
                        input_sample_l += f64::from(self.ls_h);
                        input_sample_l *= 0.5;
                        self.ls_h = input_sample_l as f32;
                    }
                    active |= selector == 45;
                    if active {
                        input_sample_l += f64::from(self.ls_g);
                        input_sample_l *= 0.5;
                        self.ls_g = input_sample_l as f32;
                    }
                    active |= selector == 46;
                    if active {
                        input_sample_l += f64::from(self.ls_f);
                        input_sample_l *= 0.5;
                        self.ls_f = input_sample_l as f32;
                    }
                    active |= selector == 47;
                    if active {
                        input_sample_l += f64::from(self.ls_e);
                        input_sample_l *= 0.5;
                        self.ls_e = input_sample_l as f32;
                    }
                    active |= selector == 48;
                    if active {
                        input_sample_l += f64::from(self.ls_d);
                        input_sample_l *= 0.5;
                        self.ls_d = input_sample_l as f32;
                    }
                    active |= selector == 49;
                    if active {
                        input_sample_l += f64::from(self.ls_c);
                        input_sample_l *= 0.5;
                        self.ls_c = input_sample_l as f32;
                    }
                    active |= selector == 50;
                    if active {
                        input_sample_l += f64::from(self.ls_b);
                        input_sample_l *= 0.5;
                        self.ls_b = input_sample_l as f32;
                    }
                    active |= selector == 51;
                    if active {
                        input_sample_l += f64::from(self.ls_a);
                        input_sample_l *= 0.5;
                        self.ls_a = input_sample_l as f32;
                    }
                }
                self.first_dry_r = input_sample_r as f32;
                input_sample_r += f64::from(self.first_avg_r);
                input_sample_r *= f64::from(0.5f32);
                self.first_avg_r = input_sample_r as f32;
                input_sample_r = f64::from(self.first_dry_r * (1.0f32 - distance))
                    + input_sample_r * f64::from(distance);
                if self.prev_distance < distance_steps {
                    {
                        let selector = self.prev_distance;
                        let mut active = false;
                        active |= selector == 0;
                        if active {
                            self.rs_a = input_sample_r as f32;
                        }
                        active |= selector == 1;
                        if active {
                            self.rs_b = input_sample_r as f32;
                        }
                        active |= selector == 2;
                        if active {
                            self.rs_c = input_sample_r as f32;
                        }
                        active |= selector == 3;
                        if active {
                            self.rs_d = input_sample_r as f32;
                        }
                        active |= selector == 4;
                        if active {
                            self.rs_e = input_sample_r as f32;
                        }
                        active |= selector == 5;
                        if active {
                            self.rs_f = input_sample_r as f32;
                        }
                        active |= selector == 6;
                        if active {
                            self.rs_g = input_sample_r as f32;
                        }
                        active |= selector == 7;
                        if active {
                            self.rs_h = input_sample_r as f32;
                        }
                        active |= selector == 8;
                        if active {
                            self.rs_i = input_sample_r as f32;
                        }
                        active |= selector == 9;
                        if active {
                            self.rs_j = input_sample_r as f32;
                        }
                        active |= selector == 10;
                        if active {
                            self.rs_k = input_sample_r as f32;
                        }
                        active |= selector == 11;
                        if active {
                            self.rs_l = input_sample_r as f32;
                        }
                        active |= selector == 12;
                        if active {
                            self.rs_m = input_sample_r as f32;
                        }
                        active |= selector == 13;
                        if active {
                            self.rs_n = input_sample_r as f32;
                        }
                        active |= selector == 14;
                        if active {
                            self.rs_o = input_sample_r as f32;
                        }
                        active |= selector == 15;
                        if active {
                            self.rs_p = input_sample_r as f32;
                        }
                        active |= selector == 16;
                        if active {
                            self.rs_q = input_sample_r as f32;
                        }
                        active |= selector == 17;
                        if active {
                            self.rs_r = input_sample_r as f32;
                        }
                        active |= selector == 18;
                        if active {
                            self.rs_s = input_sample_r as f32;
                        }
                        active |= selector == 19;
                        if active {
                            self.rs_t = input_sample_r as f32;
                        }
                        active |= selector == 20;
                        if active {
                            self.rs_u = input_sample_r as f32;
                        }
                        active |= selector == 21;
                        if active {
                            self.rs_v = input_sample_r as f32;
                        }
                        active |= selector == 22;
                        if active {
                            self.rs_w = input_sample_r as f32;
                        }
                        active |= selector == 23;
                        if active {
                            self.rs_x = input_sample_r as f32;
                        }
                        active |= selector == 24;
                        if active {
                            self.rs_y = input_sample_r as f32;
                        }
                        active |= selector == 25;
                        if active {
                            self.rs_z = input_sample_r as f32;
                        }
                        active |= selector == 26;
                        if active {
                            self.rsa = input_sample_r as f32;
                        }
                        active |= selector == 27;
                        if active {
                            self.rsb = input_sample_r as f32;
                        }
                        active |= selector == 28;
                        if active {
                            self.rsc = input_sample_r as f32;
                        }
                        active |= selector == 29;
                        if active {
                            self.rsd = input_sample_r as f32;
                        }
                        active |= selector == 30;
                        if active {
                            self.rse = input_sample_r as f32;
                        }
                        active |= selector == 31;
                        if active {
                            self.rsf = input_sample_r as f32;
                        }
                        active |= selector == 32;
                        if active {
                            self.rsg = input_sample_r as f32;
                        }
                        active |= selector == 33;
                        if active {
                            self.rsh = input_sample_r as f32;
                        }
                        active |= selector == 34;
                        if active {
                            self.rsi = input_sample_r as f32;
                        }
                        active |= selector == 35;
                        if active {
                            self.rsj = input_sample_r as f32;
                        }
                        active |= selector == 36;
                        if active {
                            self.rsk = input_sample_r as f32;
                        }
                        active |= selector == 37;
                        if active {
                            self.rsl = input_sample_r as f32;
                        }
                        active |= selector == 38;
                        if active {
                            self.rsm = input_sample_r as f32;
                        }
                        active |= selector == 39;
                        if active {
                            self.rsn = input_sample_r as f32;
                        }
                        active |= selector == 40;
                        if active {
                            self.rso = input_sample_r as f32;
                        }
                        active |= selector == 41;
                        if active {
                            self.rsp = input_sample_r as f32;
                        }
                        active |= selector == 42;
                        if active {
                            self.rsq = input_sample_r as f32;
                        }
                        active |= selector == 43;
                        if active {
                            self.rsr = input_sample_r as f32;
                        }
                        active |= selector == 44;
                        if active {
                            self.rss = input_sample_r as f32;
                        }
                        active |= selector == 45;
                        if active {
                            self.rst = input_sample_r as f32;
                        }
                        active |= selector == 46;
                        if active {
                            self.rsu = input_sample_r as f32;
                        }
                        active |= selector == 47;
                        if active {
                            self.rsv = input_sample_r as f32;
                        }
                        active |= selector == 48;
                        if active {
                            self.rsw = input_sample_r as f32;
                        }
                        active |= selector == 49;
                        if active {
                            self.rsx = input_sample_r as f32;
                        }
                        active |= selector == 50;
                        if active {
                            self.rsy = input_sample_r as f32;
                        }
                        active |= selector == 51;
                        if active {
                            self.rsz = input_sample_r as f32;
                        }
                        active |= selector == 52;
                        if active {
                            self.prev_distance = distance_steps;
                        }
                    }
                }
                {
                    let selector = 52 - distance_steps;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        input_sample_r += f64::from(self.rsz);
                        input_sample_r *= 0.5;
                        self.rsz = input_sample_r as f32;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_r += f64::from(self.rsy);
                        input_sample_r *= 0.5;
                        self.rsy = input_sample_r as f32;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_r += f64::from(self.rsx);
                        input_sample_r *= 0.5;
                        self.rsx = input_sample_r as f32;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_r += f64::from(self.rsw);
                        input_sample_r *= 0.5;
                        self.rsw = input_sample_r as f32;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_r += f64::from(self.rsv);
                        input_sample_r *= 0.5;
                        self.rsv = input_sample_r as f32;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_r += f64::from(self.rsu);
                        input_sample_r *= 0.5;
                        self.rsu = input_sample_r as f32;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_r += f64::from(self.rst);
                        input_sample_r *= 0.5;
                        self.rst = input_sample_r as f32;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_r += f64::from(self.rss);
                        input_sample_r *= 0.5;
                        self.rss = input_sample_r as f32;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_r += f64::from(self.rsr);
                        input_sample_r *= 0.5;
                        self.rsr = input_sample_r as f32;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_r += f64::from(self.rsq);
                        input_sample_r *= 0.5;
                        self.rsq = input_sample_r as f32;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_r += f64::from(self.rsp);
                        input_sample_r *= 0.5;
                        self.rsp = input_sample_r as f32;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_r += f64::from(self.rso);
                        input_sample_r *= 0.5;
                        self.rso = input_sample_r as f32;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_r += f64::from(self.rsn);
                        input_sample_r *= 0.5;
                        self.rsn = input_sample_r as f32;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_r += f64::from(self.rsm);
                        input_sample_r *= 0.5;
                        self.rsm = input_sample_r as f32;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_r += f64::from(self.rsl);
                        input_sample_r *= 0.5;
                        self.rsl = input_sample_r as f32;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_r += f64::from(self.rsk);
                        input_sample_r *= 0.5;
                        self.rsk = input_sample_r as f32;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_r += f64::from(self.rsj);
                        input_sample_r *= 0.5;
                        self.rsj = input_sample_r as f32;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_r += f64::from(self.rsi);
                        input_sample_r *= 0.5;
                        self.rsi = input_sample_r as f32;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_r += f64::from(self.rsh);
                        input_sample_r *= 0.5;
                        self.rsh = input_sample_r as f32;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_r += f64::from(self.rsg);
                        input_sample_r *= 0.5;
                        self.rsg = input_sample_r as f32;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_r += f64::from(self.rsf);
                        input_sample_r *= 0.5;
                        self.rsf = input_sample_r as f32;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_r += f64::from(self.rse);
                        input_sample_r *= 0.5;
                        self.rse = input_sample_r as f32;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_r += f64::from(self.rsd);
                        input_sample_r *= 0.5;
                        self.rsd = input_sample_r as f32;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_r += f64::from(self.rsc);
                        input_sample_r *= 0.5;
                        self.rsc = input_sample_r as f32;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_r += f64::from(self.rsb);
                        input_sample_r *= 0.5;
                        self.rsb = input_sample_r as f32;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_r += f64::from(self.rsa);
                        input_sample_r *= 0.5;
                        self.rsa = input_sample_r as f32;
                    }
                    active |= selector == 26;
                    if active {
                        input_sample_r += f64::from(self.rs_z);
                        input_sample_r *= 0.5;
                        self.rs_z = input_sample_r as f32;
                    }
                    active |= selector == 27;
                    if active {
                        input_sample_r += f64::from(self.rs_y);
                        input_sample_r *= 0.5;
                        self.rs_y = input_sample_r as f32;
                    }
                    active |= selector == 28;
                    if active {
                        input_sample_r += f64::from(self.rs_x);
                        input_sample_r *= 0.5;
                        self.rs_x = input_sample_r as f32;
                    }
                    active |= selector == 29;
                    if active {
                        input_sample_r += f64::from(self.rs_w);
                        input_sample_r *= 0.5;
                        self.rs_w = input_sample_r as f32;
                    }
                    active |= selector == 30;
                    if active {
                        input_sample_r += f64::from(self.rs_v);
                        input_sample_r *= 0.5;
                        self.rs_v = input_sample_r as f32;
                    }
                    active |= selector == 31;
                    if active {
                        input_sample_r += f64::from(self.rs_u);
                        input_sample_r *= 0.5;
                        self.rs_u = input_sample_r as f32;
                    }
                    active |= selector == 32;
                    if active {
                        input_sample_r += f64::from(self.rs_t);
                        input_sample_r *= 0.5;
                        self.rs_t = input_sample_r as f32;
                    }
                    active |= selector == 33;
                    if active {
                        input_sample_r += f64::from(self.rs_s);
                        input_sample_r *= 0.5;
                        self.rs_s = input_sample_r as f32;
                    }
                    active |= selector == 34;
                    if active {
                        input_sample_r += f64::from(self.rs_r);
                        input_sample_r *= 0.5;
                        self.rs_r = input_sample_r as f32;
                    }
                    active |= selector == 35;
                    if active {
                        input_sample_r += f64::from(self.rs_q);
                        input_sample_r *= 0.5;
                        self.rs_q = input_sample_r as f32;
                    }
                    active |= selector == 36;
                    if active {
                        input_sample_r += f64::from(self.rs_p);
                        input_sample_r *= 0.5;
                        self.rs_p = input_sample_r as f32;
                    }
                    active |= selector == 37;
                    if active {
                        input_sample_r += f64::from(self.rs_o);
                        input_sample_r *= 0.5;
                        self.rs_o = input_sample_r as f32;
                    }
                    active |= selector == 38;
                    if active {
                        input_sample_r += f64::from(self.rs_n);
                        input_sample_r *= 0.5;
                        self.rs_n = input_sample_r as f32;
                    }
                    active |= selector == 39;
                    if active {
                        input_sample_r += f64::from(self.rs_m);
                        input_sample_r *= 0.5;
                        self.rs_m = input_sample_r as f32;
                    }
                    active |= selector == 40;
                    if active {
                        input_sample_r += f64::from(self.rs_l);
                        input_sample_r *= 0.5;
                        self.rs_l = input_sample_r as f32;
                    }
                    active |= selector == 41;
                    if active {
                        input_sample_r += f64::from(self.rs_k);
                        input_sample_r *= 0.5;
                        self.rs_k = input_sample_r as f32;
                    }
                    active |= selector == 42;
                    if active {
                        input_sample_r += f64::from(self.rs_j);
                        input_sample_r *= 0.5;
                        self.rs_j = input_sample_r as f32;
                    }
                    active |= selector == 43;
                    if active {
                        input_sample_r += f64::from(self.rs_i);
                        input_sample_r *= 0.5;
                        self.rs_i = input_sample_r as f32;
                    }
                    active |= selector == 44;
                    if active {
                        input_sample_r += f64::from(self.rs_h);
                        input_sample_r *= 0.5;
                        self.rs_h = input_sample_r as f32;
                    }
                    active |= selector == 45;
                    if active {
                        input_sample_r += f64::from(self.rs_g);
                        input_sample_r *= 0.5;
                        self.rs_g = input_sample_r as f32;
                    }
                    active |= selector == 46;
                    if active {
                        input_sample_r += f64::from(self.rs_f);
                        input_sample_r *= 0.5;
                        self.rs_f = input_sample_r as f32;
                    }
                    active |= selector == 47;
                    if active {
                        input_sample_r += f64::from(self.rs_e);
                        input_sample_r *= 0.5;
                        self.rs_e = input_sample_r as f32;
                    }
                    active |= selector == 48;
                    if active {
                        input_sample_r += f64::from(self.rs_d);
                        input_sample_r *= 0.5;
                        self.rs_d = input_sample_r as f32;
                    }
                    active |= selector == 49;
                    if active {
                        input_sample_r += f64::from(self.rs_c);
                        input_sample_r *= 0.5;
                        self.rs_c = input_sample_r as f32;
                    }
                    active |= selector == 50;
                    if active {
                        input_sample_r += f64::from(self.rs_b);
                        input_sample_r *= 0.5;
                        self.rs_b = input_sample_r as f32;
                    }
                    active |= selector == 51;
                    if active {
                        input_sample_r += f64::from(self.rs_a);
                        input_sample_r *= 0.5;
                        self.rs_a = input_sample_r as f32;
                    }
                }
                self.point_al = self.point_bl;
                self.point_bl = input_sample_l as f32;
                self.point_ar = self.point_br;
                self.point_br = input_sample_r as f32;
                self.point_cycle = 0.0f32;
            }
            input_sample_l =
                f64::from(self.point_al + (self.point_bl - self.point_al) * self.point_cycle);
            input_sample_r =
                f64::from(self.point_ar + (self.point_br - self.point_ar) * self.point_cycle);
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
        let control_rt60 = params[0];
        let control_furnish = params[1];
        let control_solid_wl = params[2];
        let control_reflc_wl = params[3];
        let control_predlay = params[4];
        let control_dry_wet = params[5];
        let control_distnce = params[6];
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let point_derez: f32 = (f64::from(1.0f32) / overallscale) as f32;
        let rt_sixty: f32 =
            0.0625f32 - ((f64::from(control_rt60) * 9.99) as i32) as f32 * 0.003_125_f32;
        let furnish: i32 = 4 - (f64::from(control_furnish) * 4.99) as i32;
        let wall_dns: i32 = (f64::from(control_solid_wl) * 4.99) as i32;
        let reflect: i32 = (f64::from(control_reflc_wl) * 4.99) as i32;
        let pre_dlay: i32 =
            (f64::from(control_predlay) * 64.0 * (f64::from(control_predlay) * 64.0)) as i32;
        let wet: f32 = control_dry_wet;
        let mut distance: f32 =
            f64::powf(f64::from(control_distnce * 7.28_f32), f64::from(2.0f32)) as f32;
        let distance_steps: i32 = distance as i32;
        distance -= distance_steps as f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f32 = *left_sample as f32;
            let mut input_sample_r: f32 = *right_sample as f32;
            if f64::abs(f64::from(input_sample_l)) < 1.18e-23 {
                input_sample_l = (f64::from(self.noise.left) * 1.18e-17) as f32;
            }
            if f64::abs(f64::from(input_sample_r)) < 1.18e-23 {
                input_sample_r = (f64::from(self.noise.right) * 1.18e-17) as f32;
            }
            self.point_cycle += point_derez;
            if f64::from(self.point_cycle) > 0.9999999 {
                let dry_sample_l: f32 = input_sample_l;
                let dry_sample_r: f32 = input_sample_r;
                self.l_z[self.c_z as usize] = input_sample_l;
                self.r_z[self.c_z as usize] = input_sample_r;
                self.c_z += 1;
                if self.c_z < 0 || self.c_z > pre_dlay {
                    self.c_z = 0;
                }
                input_sample_l = self.l_z
                    [(self.c_z - (if self.c_z > pre_dlay { pre_dlay + 1 } else { 0 })) as usize];
                input_sample_r = self.r_z
                    [(self.c_z - (if self.c_z > pre_dlay { pre_dlay + 1 } else { 0 })) as usize];
                if furnish < 4 {
                    self.h_al = (f64::from(input_sample_l)
                        - f64::from(
                            self.l_a[(self.c_a + 1
                                - (if self.c_a + 1 > D4_A { D4_A + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_al += self.f_al * rt_sixty;
                    self.l_a[self.c_a as usize] = self.h_al;
                    self.h_al = (f64::from(self.h_al) * (0.5)) as f32;
                    self.h_ar = (f64::from(input_sample_r)
                        - f64::from(
                            self.r_a[(self.c_a + 1
                                - (if self.c_a + 1 > D4_A { D4_A + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_ar += self.f_ar * rt_sixty;
                    self.r_a[self.c_a as usize] = self.h_ar;
                    self.h_ar = (f64::from(self.h_ar) * (0.5)) as f32;
                    self.c_a += 1;
                    if self.c_a > D4_A {
                        self.c_a = 0;
                    }
                    self.h_al += self.l_a[self.c_a as usize];
                    self.h_ar += self.r_a[self.c_a as usize];
                } else {
                    self.l_a[self.c_a as usize] = input_sample_l + self.f_al * rt_sixty;
                    self.r_a[self.c_a as usize] = input_sample_r + self.f_ar * rt_sixty;
                    self.c_a += 1;
                    if self.c_a > D4_A {
                        self.c_a = 0;
                    }
                    self.h_al = self.l_a[self.c_a as usize];
                    self.h_ar = self.r_a[self.c_a as usize];
                }
                if furnish < 3 {
                    self.h_bl = (f64::from(input_sample_l)
                        - f64::from(
                            self.l_b[(self.c_b + 1
                                - (if self.c_b + 1 > D4_B { D4_B + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_bl += self.f_bl * rt_sixty;
                    self.l_b[self.c_b as usize] = self.h_bl;
                    self.h_bl = (f64::from(self.h_bl) * (0.5)) as f32;
                    self.h_br = (f64::from(input_sample_r)
                        - f64::from(
                            self.r_b[(self.c_b + 1
                                - (if self.c_b + 1 > D4_B { D4_B + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_br += self.f_br * rt_sixty;
                    self.r_b[self.c_b as usize] = self.h_br;
                    self.h_br = (f64::from(self.h_br) * (0.5)) as f32;
                    self.c_b += 1;
                    if self.c_b > D4_B {
                        self.c_b = 0;
                    }
                    self.h_bl += self.l_b[self.c_b as usize];
                    self.h_br += self.r_b[self.c_b as usize];
                } else {
                    self.l_b[self.c_b as usize] = input_sample_l + self.f_bl * rt_sixty;
                    self.r_b[self.c_b as usize] = input_sample_r + self.f_br * rt_sixty;
                    self.c_b += 1;
                    if self.c_b > D4_B {
                        self.c_b = 0;
                    }
                    self.h_bl = self.l_b[self.c_b as usize];
                    self.h_br = self.r_b[self.c_b as usize];
                }
                if furnish < 2 {
                    self.h_cl = (f64::from(input_sample_l)
                        - f64::from(
                            self.l_c[(self.c_c + 1
                                - (if self.c_c + 1 > D4_C { D4_C + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_cl += self.f_cl * rt_sixty;
                    self.l_c[self.c_c as usize] = self.h_cl;
                    self.h_cl = (f64::from(self.h_cl) * (0.5)) as f32;
                    self.h_cr = (f64::from(input_sample_r)
                        - f64::from(
                            self.r_c[(self.c_c + 1
                                - (if self.c_c + 1 > D4_C { D4_C + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_cr += self.f_cr * rt_sixty;
                    self.r_c[self.c_c as usize] = self.h_cr;
                    self.h_cr = (f64::from(self.h_cr) * (0.5)) as f32;
                    self.c_c += 1;
                    if self.c_c > D4_C {
                        self.c_c = 0;
                    }
                    self.h_cl += self.l_c[self.c_c as usize];
                    self.h_cr += self.r_c[self.c_c as usize];
                } else {
                    self.l_c[self.c_c as usize] = input_sample_l + self.f_cl * rt_sixty;
                    self.r_c[self.c_c as usize] = input_sample_r + self.f_cr * rt_sixty;
                    self.c_c += 1;
                    if self.c_c > D4_C {
                        self.c_c = 0;
                    }
                    self.h_cl = self.l_c[self.c_c as usize];
                    self.h_cr = self.r_c[self.c_c as usize];
                }
                if furnish < 1 {
                    self.h_dl = (f64::from(input_sample_l)
                        - f64::from(
                            self.l_d[(self.c_d + 1
                                - (if self.c_d + 1 > D4_D { D4_D + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_dl += self.f_dl * rt_sixty;
                    self.l_d[self.c_d as usize] = self.h_dl;
                    self.h_dl = (f64::from(self.h_dl) * (0.5)) as f32;
                    self.h_dr = (f64::from(input_sample_r)
                        - f64::from(
                            self.r_d[(self.c_d + 1
                                - (if self.c_d + 1 > D4_D { D4_D + 1 } else { 0 }))
                                as usize],
                        ) * 0.5) as f32;
                    self.h_dr += self.f_dr * rt_sixty;
                    self.r_d[self.c_d as usize] = self.h_dr;
                    self.h_dr = (f64::from(self.h_dr) * (0.5)) as f32;
                    self.c_d += 1;
                    if self.c_d > D4_D {
                        self.c_d = 0;
                    }
                    self.h_dl += self.l_d[self.c_d as usize];
                    self.h_dr += self.r_d[self.c_d as usize];
                } else {
                    self.l_d[self.c_d as usize] = input_sample_l + self.f_dl * rt_sixty;
                    self.r_d[self.c_d as usize] = input_sample_r + self.f_dr * rt_sixty;
                    self.c_d += 1;
                    if self.c_d > D4_D {
                        self.c_d = 0;
                    }
                    self.h_dl = self.l_d[self.c_d as usize];
                    self.h_dr = self.r_d[self.c_d as usize];
                }
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.l_e[self.c_e as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_f[self.c_f as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_g[self.c_g as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_h[self.c_h as usize] = self.h_dl * 2.0f32 + self.h_el;
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.r_e[self.c_e as usize] = self.h_ar * 2.0f32 + self.h_er;
                self.r_f[self.c_f as usize] = self.h_br * 2.0f32 + self.h_er;
                self.r_g[self.c_g as usize] = self.h_cr * 2.0f32 + self.h_er;
                self.r_h[self.c_h as usize] = self.h_dr * 2.0f32 + self.h_er;
                self.c_e += 1;
                self.c_f += 1;
                self.c_g += 1;
                self.c_h += 1;
                if self.c_e > D4_E {
                    self.c_e = 0;
                }
                if self.c_f > D4_F {
                    self.c_f = 0;
                }
                if self.c_g > D4_G {
                    self.c_g = 0;
                }
                if self.c_h > D4_H {
                    self.c_h = 0;
                }
                self.h_al = self.l_e[self.c_e as usize];
                self.h_bl = self.l_f[self.c_f as usize];
                self.h_cl = self.l_g[self.c_g as usize];
                self.h_dl = self.l_h[self.c_h as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.l_i[self.c_i as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_j[self.c_j as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_k[self.c_k as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_l[self.c_l as usize] = self.h_dl * 2.0f32 + self.h_el;
                self.h_ar = self.r_e[self.c_e as usize];
                self.h_br = self.r_f[self.c_f as usize];
                self.h_cr = self.r_g[self.c_g as usize];
                self.h_dr = self.r_h[self.c_h as usize];
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.r_i[self.c_i as usize] = self.h_ar * 2.0f32 + self.h_er;
                self.r_j[self.c_j as usize] = self.h_br * 2.0f32 + self.h_er;
                self.r_k[self.c_k as usize] = self.h_cr * 2.0f32 + self.h_er;
                self.r_l[self.c_l as usize] = self.h_dr * 2.0f32 + self.h_er;
                self.c_i += 1;
                self.c_j += 1;
                self.c_k += 1;
                self.c_l += 1;
                if self.c_i > D4_I {
                    self.c_i = 0;
                }
                if self.c_j > D4_J {
                    self.c_j = 0;
                }
                if self.c_k > D4_K {
                    self.c_k = 0;
                }
                if self.c_l > D4_L {
                    self.c_l = 0;
                }
                self.h_al = self.l_i[self.c_i as usize];
                self.h_bl = self.l_j[self.c_j as usize];
                self.h_cl = self.l_k[self.c_k as usize];
                self.h_dl = self.l_l[self.c_l as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.l_m[self.c_m as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_n[self.c_n as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_o[self.c_o as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_p[self.c_p as usize] = self.h_dl * 2.0f32 + self.h_el;
                self.h_ar = self.r_i[self.c_i as usize];
                self.h_br = self.r_j[self.c_j as usize];
                self.h_cr = self.r_k[self.c_k as usize];
                self.h_dr = self.r_l[self.c_l as usize];
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.r_m[self.c_m as usize] = self.h_ar * 2.0f32 + self.h_er;
                self.r_n[self.c_n as usize] = self.h_br * 2.0f32 + self.h_er;
                self.r_o[self.c_o as usize] = self.h_cr * 2.0f32 + self.h_er;
                self.r_p[self.c_p as usize] = self.h_dr * 2.0f32 + self.h_er;
                self.c_m += 1;
                self.c_n += 1;
                self.c_o += 1;
                self.c_p += 1;
                if self.c_m > D4_M {
                    self.c_m = 0;
                }
                if self.c_n > D4_N {
                    self.c_n = 0;
                }
                if self.c_o > D4_O {
                    self.c_o = 0;
                }
                if self.c_p > D4_P {
                    self.c_p = 0;
                }
                self.h_al = self.l_m[self.c_m as usize];
                self.h_bl = self.l_n[self.c_n as usize];
                self.h_cl = self.l_o[self.c_o as usize];
                self.h_dl = self.l_p[self.c_p as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.f_al = self.h_al * 2.0f32 + self.h_el;
                self.f_bl = self.h_bl * 2.0f32 + self.h_el;
                self.f_cl = self.h_cl * 2.0f32 + self.h_el;
                self.f_dl = self.h_dl * 2.0f32 + self.h_el;
                self.h_ar = self.r_m[self.c_m as usize];
                self.h_br = self.r_n[self.c_n as usize];
                self.h_cr = self.r_o[self.c_o as usize];
                self.h_dr = self.r_p[self.c_p as usize];
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.f_ar = self.h_ar * 2.0f32 + self.h_er;
                self.f_br = self.h_br * 2.0f32 + self.h_er;
                self.f_cr = self.h_cr * 2.0f32 + self.h_er;
                self.f_dr = self.h_dr * 2.0f32 + self.h_er;
                {
                    let selector = reflect;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.f_al = (self.f_al + self.fl_al) * 0.5f32;
                        self.fl_al = self.f_al;
                        self.f_ar = (self.f_ar + self.fl_ar) * 0.5f32;
                        self.fl_ar = self.f_ar;
                    }
                    active |= selector == 1;
                    if active {
                        self.f_bl = (self.f_bl + self.fl_bl) * 0.5f32;
                        self.fl_bl = self.f_bl;
                        self.f_br = (self.f_br + self.fl_br) * 0.5f32;
                        self.fl_br = self.f_br;
                    }
                    active |= selector == 2;
                    if active {
                        self.f_cl = (self.f_cl + self.fl_cl) * 0.5f32;
                        self.fl_cl = self.f_cl;
                        self.f_cr = (self.f_cr + self.fl_cr) * 0.5f32;
                        self.fl_cr = self.f_cr;
                    }
                    active |= selector == 3;
                    if active {
                        self.f_dl = (self.f_dl + self.fl_dl) * 0.5f32;
                        self.fl_dl = self.f_dl;
                        self.f_dr = (self.f_dr + self.fl_dr) * 0.5f32;
                        self.fl_dr = self.f_dr;
                    }
                }
                {
                    let selector = wall_dns;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.fh_al *= 0.5f32;
                        self.f_al -= self.fh_al * 0.0625f32;
                        self.fh_al += self.f_al;
                        self.fh_ar *= 0.5f32;
                        self.f_ar -= self.fh_ar * 0.0625f32;
                        self.fh_ar += self.f_ar;
                    }
                    active |= selector == 1;
                    if active {
                        self.fh_bl *= 0.5f32;
                        self.f_bl -= self.fh_bl * 0.0625f32;
                        self.fh_bl += self.f_bl;
                        self.fh_br *= 0.5f32;
                        self.f_br -= self.fh_br * 0.0625f32;
                        self.fh_br += self.f_br;
                    }
                    active |= selector == 2;
                    if active {
                        self.fh_cl *= 0.5f32;
                        self.f_cl -= self.fh_cl * 0.0625f32;
                        self.fh_cl += self.f_cl;
                        self.fh_cr *= 0.5f32;
                        self.f_cr -= self.fh_cr * 0.0625f32;
                        self.fh_cr += self.f_cr;
                    }
                    active |= selector == 3;
                    if active {
                        self.fh_dl *= 0.5f32;
                        self.f_dl -= self.fh_dl * 0.0625f32;
                        self.fh_dl += self.f_dl;
                        self.fh_dr *= 0.5f32;
                        self.f_dr -= self.fh_dr * 0.0625f32;
                        self.fh_dr += self.f_dr;
                    }
                }
                input_sample_l =
                    (f64::from(self.h_al + self.h_bl + self.h_cl + self.h_dl) * 0.0625) as f32;
                input_sample_r =
                    (f64::from(self.h_ar + self.h_br + self.h_cr + self.h_dr) * 0.0625) as f32;
                input_sample_l = (f64::from(input_sample_l * wet)
                    + f64::from(dry_sample_l) * (1.0 - f64::from(wet)))
                    as f32;
                input_sample_r = (f64::from(input_sample_r * wet)
                    + f64::from(dry_sample_r) * (1.0 - f64::from(wet)))
                    as f32;
                self.first_dry_l = input_sample_l;
                input_sample_l += self.first_avg_l;
                input_sample_l *= 0.5f32;
                self.first_avg_l = input_sample_l;
                input_sample_l = self.first_dry_l * (1.0f32 - distance) + input_sample_l * distance;
                if self.prev_distance < distance_steps {
                    {
                        let selector = self.prev_distance;
                        let mut active = false;
                        active |= selector == 0;
                        if active {
                            self.ls_a = input_sample_l;
                        }
                        active |= selector == 1;
                        if active {
                            self.ls_b = input_sample_l;
                        }
                        active |= selector == 2;
                        if active {
                            self.ls_c = input_sample_l;
                        }
                        active |= selector == 3;
                        if active {
                            self.ls_d = input_sample_l;
                        }
                        active |= selector == 4;
                        if active {
                            self.ls_e = input_sample_l;
                        }
                        active |= selector == 5;
                        if active {
                            self.ls_f = input_sample_l;
                        }
                        active |= selector == 6;
                        if active {
                            self.ls_g = input_sample_l;
                        }
                        active |= selector == 7;
                        if active {
                            self.ls_h = input_sample_l;
                        }
                        active |= selector == 8;
                        if active {
                            self.ls_i = input_sample_l;
                        }
                        active |= selector == 9;
                        if active {
                            self.ls_j = input_sample_l;
                        }
                        active |= selector == 10;
                        if active {
                            self.ls_k = input_sample_l;
                        }
                        active |= selector == 11;
                        if active {
                            self.ls_l = input_sample_l;
                        }
                        active |= selector == 12;
                        if active {
                            self.ls_m = input_sample_l;
                        }
                        active |= selector == 13;
                        if active {
                            self.ls_n = input_sample_l;
                        }
                        active |= selector == 14;
                        if active {
                            self.ls_o = input_sample_l;
                        }
                        active |= selector == 15;
                        if active {
                            self.ls_p = input_sample_l;
                        }
                        active |= selector == 16;
                        if active {
                            self.ls_q = input_sample_l;
                        }
                        active |= selector == 17;
                        if active {
                            self.ls_r = input_sample_l;
                        }
                        active |= selector == 18;
                        if active {
                            self.ls_s = input_sample_l;
                        }
                        active |= selector == 19;
                        if active {
                            self.ls_t = input_sample_l;
                        }
                        active |= selector == 20;
                        if active {
                            self.ls_u = input_sample_l;
                        }
                        active |= selector == 21;
                        if active {
                            self.ls_v = input_sample_l;
                        }
                        active |= selector == 22;
                        if active {
                            self.ls_w = input_sample_l;
                        }
                        active |= selector == 23;
                        if active {
                            self.ls_x = input_sample_l;
                        }
                        active |= selector == 24;
                        if active {
                            self.ls_y = input_sample_l;
                        }
                        active |= selector == 25;
                        if active {
                            self.ls_z = input_sample_l;
                        }
                        active |= selector == 26;
                        if active {
                            self.lsa = input_sample_l;
                        }
                        active |= selector == 27;
                        if active {
                            self.lsb = input_sample_l;
                        }
                        active |= selector == 28;
                        if active {
                            self.lsc = input_sample_l;
                        }
                        active |= selector == 29;
                        if active {
                            self.lsd = input_sample_l;
                        }
                        active |= selector == 30;
                        if active {
                            self.lse = input_sample_l;
                        }
                        active |= selector == 31;
                        if active {
                            self.lsf = input_sample_l;
                        }
                        active |= selector == 32;
                        if active {
                            self.lsg = input_sample_l;
                        }
                        active |= selector == 33;
                        if active {
                            self.lsh = input_sample_l;
                        }
                        active |= selector == 34;
                        if active {
                            self.lsi = input_sample_l;
                        }
                        active |= selector == 35;
                        if active {
                            self.lsj = input_sample_l;
                        }
                        active |= selector == 36;
                        if active {
                            self.lsk = input_sample_l;
                        }
                        active |= selector == 37;
                        if active {
                            self.lsl = input_sample_l;
                        }
                        active |= selector == 38;
                        if active {
                            self.lsm = input_sample_l;
                        }
                        active |= selector == 39;
                        if active {
                            self.lsn = input_sample_l;
                        }
                        active |= selector == 40;
                        if active {
                            self.lso = input_sample_l;
                        }
                        active |= selector == 41;
                        if active {
                            self.lsp = input_sample_l;
                        }
                        active |= selector == 42;
                        if active {
                            self.lsq = input_sample_l;
                        }
                        active |= selector == 43;
                        if active {
                            self.lsr = input_sample_l;
                        }
                        active |= selector == 44;
                        if active {
                            self.lss = input_sample_l;
                        }
                        active |= selector == 45;
                        if active {
                            self.lst = input_sample_l;
                        }
                        active |= selector == 46;
                        if active {
                            self.lsu = input_sample_l;
                        }
                        active |= selector == 47;
                        if active {
                            self.lsv = input_sample_l;
                        }
                        active |= selector == 48;
                        if active {
                            self.lsw = input_sample_l;
                        }
                        active |= selector == 49;
                        if active {
                            self.lsx = input_sample_l;
                        }
                        active |= selector == 50;
                        if active {
                            self.lsy = input_sample_l;
                        }
                        active |= selector == 51;
                        if active {
                            self.lsz = input_sample_l;
                        }
                    }
                }
                {
                    let selector = 52 - distance_steps;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        input_sample_l += self.lsz;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsz = input_sample_l;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_l += self.lsy;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsy = input_sample_l;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_l += self.lsx;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsx = input_sample_l;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_l += self.lsw;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsw = input_sample_l;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_l += self.lsv;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsv = input_sample_l;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_l += self.lsu;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsu = input_sample_l;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_l += self.lst;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lst = input_sample_l;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_l += self.lss;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lss = input_sample_l;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_l += self.lsr;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsr = input_sample_l;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_l += self.lsq;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsq = input_sample_l;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_l += self.lsp;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsp = input_sample_l;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_l += self.lso;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lso = input_sample_l;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_l += self.lsn;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsn = input_sample_l;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_l += self.lsm;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsm = input_sample_l;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_l += self.lsl;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsl = input_sample_l;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_l += self.lsk;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsk = input_sample_l;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_l += self.lsj;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsj = input_sample_l;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_l += self.lsi;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsi = input_sample_l;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_l += self.lsh;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsh = input_sample_l;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_l += self.lsg;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsg = input_sample_l;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_l += self.lsf;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsf = input_sample_l;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_l += self.lse;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lse = input_sample_l;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_l += self.lsd;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsd = input_sample_l;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_l += self.lsc;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsc = input_sample_l;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_l += self.lsb;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsb = input_sample_l;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_l += self.lsa;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.lsa = input_sample_l;
                    }
                    active |= selector == 26;
                    if active {
                        input_sample_l += self.ls_z;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_z = input_sample_l;
                    }
                    active |= selector == 27;
                    if active {
                        input_sample_l += self.ls_y;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_y = input_sample_l;
                    }
                    active |= selector == 28;
                    if active {
                        input_sample_l += self.ls_x;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_x = input_sample_l;
                    }
                    active |= selector == 29;
                    if active {
                        input_sample_l += self.ls_w;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_w = input_sample_l;
                    }
                    active |= selector == 30;
                    if active {
                        input_sample_l += self.ls_v;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_v = input_sample_l;
                    }
                    active |= selector == 31;
                    if active {
                        input_sample_l += self.ls_u;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_u = input_sample_l;
                    }
                    active |= selector == 32;
                    if active {
                        input_sample_l += self.ls_t;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_t = input_sample_l;
                    }
                    active |= selector == 33;
                    if active {
                        input_sample_l += self.ls_s;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_s = input_sample_l;
                    }
                    active |= selector == 34;
                    if active {
                        input_sample_l += self.ls_r;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_r = input_sample_l;
                    }
                    active |= selector == 35;
                    if active {
                        input_sample_l += self.ls_q;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_q = input_sample_l;
                    }
                    active |= selector == 36;
                    if active {
                        input_sample_l += self.ls_p;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_p = input_sample_l;
                    }
                    active |= selector == 37;
                    if active {
                        input_sample_l += self.ls_o;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_o = input_sample_l;
                    }
                    active |= selector == 38;
                    if active {
                        input_sample_l += self.ls_n;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_n = input_sample_l;
                    }
                    active |= selector == 39;
                    if active {
                        input_sample_l += self.ls_m;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_m = input_sample_l;
                    }
                    active |= selector == 40;
                    if active {
                        input_sample_l += self.ls_l;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_l = input_sample_l;
                    }
                    active |= selector == 41;
                    if active {
                        input_sample_l += self.ls_k;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_k = input_sample_l;
                    }
                    active |= selector == 42;
                    if active {
                        input_sample_l += self.ls_j;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_j = input_sample_l;
                    }
                    active |= selector == 43;
                    if active {
                        input_sample_l += self.ls_i;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_i = input_sample_l;
                    }
                    active |= selector == 44;
                    if active {
                        input_sample_l += self.ls_h;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_h = input_sample_l;
                    }
                    active |= selector == 45;
                    if active {
                        input_sample_l += self.ls_g;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_g = input_sample_l;
                    }
                    active |= selector == 46;
                    if active {
                        input_sample_l += self.ls_f;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_f = input_sample_l;
                    }
                    active |= selector == 47;
                    if active {
                        input_sample_l += self.ls_e;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_e = input_sample_l;
                    }
                    active |= selector == 48;
                    if active {
                        input_sample_l += self.ls_d;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_d = input_sample_l;
                    }
                    active |= selector == 49;
                    if active {
                        input_sample_l += self.ls_c;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_c = input_sample_l;
                    }
                    active |= selector == 50;
                    if active {
                        input_sample_l += self.ls_b;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_b = input_sample_l;
                    }
                    active |= selector == 51;
                    if active {
                        input_sample_l += self.ls_a;
                        input_sample_l = (f64::from(input_sample_l) * (0.5)) as f32;
                        self.ls_a = input_sample_l;
                    }
                }
                self.first_dry_r = input_sample_r;
                input_sample_r += self.first_avg_r;
                input_sample_r *= 0.5f32;
                self.first_avg_r = input_sample_r;
                input_sample_r = self.first_dry_r * (1.0f32 - distance) + input_sample_r * distance;
                if self.prev_distance < distance_steps {
                    {
                        let selector = self.prev_distance;
                        let mut active = false;
                        active |= selector == 0;
                        if active {
                            self.rs_a = input_sample_r;
                        }
                        active |= selector == 1;
                        if active {
                            self.rs_b = input_sample_r;
                        }
                        active |= selector == 2;
                        if active {
                            self.rs_c = input_sample_r;
                        }
                        active |= selector == 3;
                        if active {
                            self.rs_d = input_sample_r;
                        }
                        active |= selector == 4;
                        if active {
                            self.rs_e = input_sample_r;
                        }
                        active |= selector == 5;
                        if active {
                            self.rs_f = input_sample_r;
                        }
                        active |= selector == 6;
                        if active {
                            self.rs_g = input_sample_r;
                        }
                        active |= selector == 7;
                        if active {
                            self.rs_h = input_sample_r;
                        }
                        active |= selector == 8;
                        if active {
                            self.rs_i = input_sample_r;
                        }
                        active |= selector == 9;
                        if active {
                            self.rs_j = input_sample_r;
                        }
                        active |= selector == 10;
                        if active {
                            self.rs_k = input_sample_r;
                        }
                        active |= selector == 11;
                        if active {
                            self.rs_l = input_sample_r;
                        }
                        active |= selector == 12;
                        if active {
                            self.rs_m = input_sample_r;
                        }
                        active |= selector == 13;
                        if active {
                            self.rs_n = input_sample_r;
                        }
                        active |= selector == 14;
                        if active {
                            self.rs_o = input_sample_r;
                        }
                        active |= selector == 15;
                        if active {
                            self.rs_p = input_sample_r;
                        }
                        active |= selector == 16;
                        if active {
                            self.rs_q = input_sample_r;
                        }
                        active |= selector == 17;
                        if active {
                            self.rs_r = input_sample_r;
                        }
                        active |= selector == 18;
                        if active {
                            self.rs_s = input_sample_r;
                        }
                        active |= selector == 19;
                        if active {
                            self.rs_t = input_sample_r;
                        }
                        active |= selector == 20;
                        if active {
                            self.rs_u = input_sample_r;
                        }
                        active |= selector == 21;
                        if active {
                            self.rs_v = input_sample_r;
                        }
                        active |= selector == 22;
                        if active {
                            self.rs_w = input_sample_r;
                        }
                        active |= selector == 23;
                        if active {
                            self.rs_x = input_sample_r;
                        }
                        active |= selector == 24;
                        if active {
                            self.rs_y = input_sample_r;
                        }
                        active |= selector == 25;
                        if active {
                            self.rs_z = input_sample_r;
                        }
                        active |= selector == 26;
                        if active {
                            self.rsa = input_sample_r;
                        }
                        active |= selector == 27;
                        if active {
                            self.rsb = input_sample_r;
                        }
                        active |= selector == 28;
                        if active {
                            self.rsc = input_sample_r;
                        }
                        active |= selector == 29;
                        if active {
                            self.rsd = input_sample_r;
                        }
                        active |= selector == 30;
                        if active {
                            self.rse = input_sample_r;
                        }
                        active |= selector == 31;
                        if active {
                            self.rsf = input_sample_r;
                        }
                        active |= selector == 32;
                        if active {
                            self.rsg = input_sample_r;
                        }
                        active |= selector == 33;
                        if active {
                            self.rsh = input_sample_r;
                        }
                        active |= selector == 34;
                        if active {
                            self.rsi = input_sample_r;
                        }
                        active |= selector == 35;
                        if active {
                            self.rsj = input_sample_r;
                        }
                        active |= selector == 36;
                        if active {
                            self.rsk = input_sample_r;
                        }
                        active |= selector == 37;
                        if active {
                            self.rsl = input_sample_r;
                        }
                        active |= selector == 38;
                        if active {
                            self.rsm = input_sample_r;
                        }
                        active |= selector == 39;
                        if active {
                            self.rsn = input_sample_r;
                        }
                        active |= selector == 40;
                        if active {
                            self.rso = input_sample_r;
                        }
                        active |= selector == 41;
                        if active {
                            self.rsp = input_sample_r;
                        }
                        active |= selector == 42;
                        if active {
                            self.rsq = input_sample_r;
                        }
                        active |= selector == 43;
                        if active {
                            self.rsr = input_sample_r;
                        }
                        active |= selector == 44;
                        if active {
                            self.rss = input_sample_r;
                        }
                        active |= selector == 45;
                        if active {
                            self.rst = input_sample_r;
                        }
                        active |= selector == 46;
                        if active {
                            self.rsu = input_sample_r;
                        }
                        active |= selector == 47;
                        if active {
                            self.rsv = input_sample_r;
                        }
                        active |= selector == 48;
                        if active {
                            self.rsw = input_sample_r;
                        }
                        active |= selector == 49;
                        if active {
                            self.rsx = input_sample_r;
                        }
                        active |= selector == 50;
                        if active {
                            self.rsy = input_sample_r;
                        }
                        active |= selector == 51;
                        if active {
                            self.rsz = input_sample_r;
                        }
                        active |= selector == 52;
                        if active {
                            self.prev_distance = distance_steps;
                        }
                    }
                }
                {
                    let selector = 52 - distance_steps;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        input_sample_r += self.rsz;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsz = input_sample_r;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_r += self.rsy;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsy = input_sample_r;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_r += self.rsx;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsx = input_sample_r;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_r += self.rsw;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsw = input_sample_r;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_r += self.rsv;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsv = input_sample_r;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_r += self.rsu;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsu = input_sample_r;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_r += self.rst;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rst = input_sample_r;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_r += self.rss;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rss = input_sample_r;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_r += self.rsr;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsr = input_sample_r;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_r += self.rsq;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsq = input_sample_r;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_r += self.rsp;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsp = input_sample_r;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_r += self.rso;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rso = input_sample_r;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_r += self.rsn;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsn = input_sample_r;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_r += self.rsm;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsm = input_sample_r;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_r += self.rsl;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsl = input_sample_r;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_r += self.rsk;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsk = input_sample_r;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_r += self.rsj;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsj = input_sample_r;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_r += self.rsi;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsi = input_sample_r;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_r += self.rsh;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsh = input_sample_r;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_r += self.rsg;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsg = input_sample_r;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_r += self.rsf;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsf = input_sample_r;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_r += self.rse;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rse = input_sample_r;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_r += self.rsd;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsd = input_sample_r;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_r += self.rsc;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsc = input_sample_r;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_r += self.rsb;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsb = input_sample_r;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_r += self.rsa;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rsa = input_sample_r;
                    }
                    active |= selector == 26;
                    if active {
                        input_sample_r += self.rs_z;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_z = input_sample_r;
                    }
                    active |= selector == 27;
                    if active {
                        input_sample_r += self.rs_y;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_y = input_sample_r;
                    }
                    active |= selector == 28;
                    if active {
                        input_sample_r += self.rs_x;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_x = input_sample_r;
                    }
                    active |= selector == 29;
                    if active {
                        input_sample_r += self.rs_w;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_w = input_sample_r;
                    }
                    active |= selector == 30;
                    if active {
                        input_sample_r += self.rs_v;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_v = input_sample_r;
                    }
                    active |= selector == 31;
                    if active {
                        input_sample_r += self.rs_u;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_u = input_sample_r;
                    }
                    active |= selector == 32;
                    if active {
                        input_sample_r += self.rs_t;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_t = input_sample_r;
                    }
                    active |= selector == 33;
                    if active {
                        input_sample_r += self.rs_s;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_s = input_sample_r;
                    }
                    active |= selector == 34;
                    if active {
                        input_sample_r += self.rs_r;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_r = input_sample_r;
                    }
                    active |= selector == 35;
                    if active {
                        input_sample_r += self.rs_q;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_q = input_sample_r;
                    }
                    active |= selector == 36;
                    if active {
                        input_sample_r += self.rs_p;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_p = input_sample_r;
                    }
                    active |= selector == 37;
                    if active {
                        input_sample_r += self.rs_o;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_o = input_sample_r;
                    }
                    active |= selector == 38;
                    if active {
                        input_sample_r += self.rs_n;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_n = input_sample_r;
                    }
                    active |= selector == 39;
                    if active {
                        input_sample_r += self.rs_m;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_m = input_sample_r;
                    }
                    active |= selector == 40;
                    if active {
                        input_sample_r += self.rs_l;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_l = input_sample_r;
                    }
                    active |= selector == 41;
                    if active {
                        input_sample_r += self.rs_k;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_k = input_sample_r;
                    }
                    active |= selector == 42;
                    if active {
                        input_sample_r += self.rs_j;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_j = input_sample_r;
                    }
                    active |= selector == 43;
                    if active {
                        input_sample_r += self.rs_i;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_i = input_sample_r;
                    }
                    active |= selector == 44;
                    if active {
                        input_sample_r += self.rs_h;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_h = input_sample_r;
                    }
                    active |= selector == 45;
                    if active {
                        input_sample_r += self.rs_g;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_g = input_sample_r;
                    }
                    active |= selector == 46;
                    if active {
                        input_sample_r += self.rs_f;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_f = input_sample_r;
                    }
                    active |= selector == 47;
                    if active {
                        input_sample_r += self.rs_e;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_e = input_sample_r;
                    }
                    active |= selector == 48;
                    if active {
                        input_sample_r += self.rs_d;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_d = input_sample_r;
                    }
                    active |= selector == 49;
                    if active {
                        input_sample_r += self.rs_c;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_c = input_sample_r;
                    }
                    active |= selector == 50;
                    if active {
                        input_sample_r += self.rs_b;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_b = input_sample_r;
                    }
                    active |= selector == 51;
                    if active {
                        input_sample_r += self.rs_a;
                        input_sample_r = (f64::from(input_sample_r) * (0.5)) as f32;
                        self.rs_a = input_sample_r;
                    }
                }
                self.point_al = self.point_bl;
                self.point_bl = input_sample_l;
                self.point_ar = self.point_br;
                self.point_br = input_sample_r;
                self.point_cycle = 0.0f32;
            }
            input_sample_l = self.point_al + (self.point_bl - self.point_al) * self.point_cycle;
            input_sample_r = self.point_ar + (self.point_br - self.point_ar) * self.point_cycle;
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l = (f64::from(input_sample_l)
                + ((f64::from(self.noise.left) - 2147483647.0)
                    * 3.553e-44
                    * f64::powf(2.0, f64::from(expon + 62)))) as f32;
            expon = crate::noise::exponent(f64::from(input_sample_r));
            crate::noise::xorshift(&mut self.noise.right);
            crate::noise::decorrelate(self.noise.left, &mut self.noise.right);
            input_sample_r = (f64::from(input_sample_r)
                + ((f64::from(self.noise.right) - 2147483647.0)
                    * 3.553e-44
                    * f64::powf(2.0, f64::from(expon + 62)))) as f32;
            *left_sample = f64::from(input_sample_l);
            *right_sample = f64::from(input_sample_r);
        }
    }
}
