//! kRockstar2 · Airwindows (MIT)
use crate::reverb::matrix::{EarlyMatrix, LateMatrix, Topology};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kRockstar2",
    "rskro2",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Positin", 0.75),
        Parameter::new("DownRez", 1.0),
        Parameter::new("Distnce", 0.25),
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
    first_dry_l: f64,
    first_avg_l: f64,
    ls_a: f64,
    ls_b: f64,
    ls_c: f64,
    ls_d: f64,
    ls_e: f64,
    ls_f: f64,
    ls_g: f64,
    ls_h: f64,
    ls_i: f64,
    ls_j: f64,
    ls_k: f64,
    ls_l: f64,
    ls_m: f64,
    ls_n: f64,
    ls_o: f64,
    ls_p: f64,
    ls_q: f64,
    ls_r: f64,
    ls_s: f64,
    ls_t: f64,
    ls_u: f64,
    ls_v: f64,
    ls_w: f64,
    ls_x: f64,
    ls_y: f64,
    ls_z: f64,
    lsa: f64,
    lsb: f64,
    lsc: f64,
    lsd: f64,
    lse: f64,
    lsf: f64,
    lsg: f64,
    lsh: f64,
    lsi: f64,
    lsj: f64,
    lsk: f64,
    lsl: f64,
    lsm: f64,
    lsn: f64,
    lso: f64,
    lsp: f64,
    lsq: f64,
    lsr: f64,
    lss: f64,
    lst: f64,
    lsu: f64,
    lsv: f64,
    lsw: f64,
    lsx: f64,
    lsy: f64,
    lsz: f64,
    first_dry_r: f64,
    first_avg_r: f64,
    rs_a: f64,
    rs_b: f64,
    rs_c: f64,
    rs_d: f64,
    rs_e: f64,
    rs_f: f64,
    rs_g: f64,
    rs_h: f64,
    rs_i: f64,
    rs_j: f64,
    rs_k: f64,
    rs_l: f64,
    rs_m: f64,
    rs_n: f64,
    rs_o: f64,
    rs_p: f64,
    rs_q: f64,
    rs_r: f64,
    rs_s: f64,
    rs_t: f64,
    rs_u: f64,
    rs_v: f64,
    rs_w: f64,
    rs_x: f64,
    rs_y: f64,
    rs_z: f64,
    rsa: f64,
    rsb: f64,
    rsc: f64,
    rsd: f64,
    rse: f64,
    rsf: f64,
    rsg: f64,
    rsh: f64,
    rsi: f64,
    rsj: f64,
    rsk: f64,
    rsl: f64,
    rsm: f64,
    rsn: f64,
    rso: f64,
    rsp: f64,
    rsq: f64,
    rsr: f64,
    rss: f64,
    rst: f64,
    rsu: f64,
    rsv: f64,
    rsw: f64,
    rsx: f64,
    rsy: f64,
    rsz: f64,
    firstdryl: f64,
    firstavgl: f64,
    firstdryr: f64,
    firstavgr: f64,
    prev_distance: i32,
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
            firstdryl: 0.0,
            firstavgl: 0.0,
            firstdryr: 0.0,
            firstavgr: 0.0,
            prev_distance: 0,
            room_noise_l: 0.0,
            room_noise_r: 0.0006,
            room_timer_l: 0,
            room_timer_r: 0,
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state.first_avg_l = 0.0;
        state.first_dry_l = state.first_avg_l;
        state.ls_m = 0.0;
        state.ls_l = state.ls_m;
        state.ls_k = state.ls_l;
        state.ls_j = state.ls_k;
        state.ls_i = state.ls_j;
        state.ls_h = state.ls_i;
        state.ls_g = state.ls_h;
        state.ls_f = state.ls_g;
        state.ls_e = state.ls_f;
        state.ls_d = state.ls_e;
        state.ls_c = state.ls_d;
        state.ls_b = state.ls_c;
        state.ls_a = state.ls_b;
        state.ls_z = 0.0;
        state.ls_y = state.ls_z;
        state.ls_x = state.ls_y;
        state.ls_w = state.ls_x;
        state.ls_v = state.ls_w;
        state.ls_u = state.ls_v;
        state.ls_t = state.ls_u;
        state.ls_s = state.ls_t;
        state.ls_r = state.ls_s;
        state.ls_q = state.ls_r;
        state.ls_p = state.ls_q;
        state.ls_o = state.ls_p;
        state.ls_n = state.ls_o;
        state.lsm = 0.0;
        state.lsl = state.lsm;
        state.lsk = state.lsl;
        state.lsj = state.lsk;
        state.lsi = state.lsj;
        state.lsh = state.lsi;
        state.lsg = state.lsh;
        state.lsf = state.lsg;
        state.lse = state.lsf;
        state.lsd = state.lse;
        state.lsc = state.lsd;
        state.lsb = state.lsc;
        state.lsa = state.lsb;
        state.lsz = 0.0;
        state.lsy = state.lsz;
        state.lsx = state.lsy;
        state.lsw = state.lsx;
        state.lsv = state.lsw;
        state.lsu = state.lsv;
        state.lst = state.lsu;
        state.lss = state.lst;
        state.lsr = state.lss;
        state.lsq = state.lsr;
        state.lsp = state.lsq;
        state.lso = state.lsp;
        state.lsn = state.lso;
        state.first_avg_r = 0.0;
        state.first_dry_r = state.first_avg_r;
        state.rs_m = 0.0;
        state.rs_l = state.rs_m;
        state.rs_k = state.rs_l;
        state.rs_j = state.rs_k;
        state.rs_i = state.rs_j;
        state.rs_h = state.rs_i;
        state.rs_g = state.rs_h;
        state.rs_f = state.rs_g;
        state.rs_e = state.rs_f;
        state.rs_d = state.rs_e;
        state.rs_c = state.rs_d;
        state.rs_b = state.rs_c;
        state.rs_a = state.rs_b;
        state.rs_z = 0.0;
        state.rs_y = state.rs_z;
        state.rs_x = state.rs_y;
        state.rs_w = state.rs_x;
        state.rs_v = state.rs_w;
        state.rs_u = state.rs_v;
        state.rs_t = state.rs_u;
        state.rs_s = state.rs_t;
        state.rs_r = state.rs_s;
        state.rs_q = state.rs_r;
        state.rs_p = state.rs_q;
        state.rs_o = state.rs_p;
        state.rs_n = state.rs_o;
        state.rsm = 0.0;
        state.rsl = state.rsm;
        state.rsk = state.rsl;
        state.rsj = state.rsk;
        state.rsi = state.rsj;
        state.rsh = state.rsi;
        state.rsg = state.rsh;
        state.rsf = state.rsg;
        state.rse = state.rsf;
        state.rsd = state.rse;
        state.rsc = state.rsd;
        state.rsb = state.rsc;
        state.rsa = state.rsb;
        state.rsz = 0.0;
        state.rsy = state.rsz;
        state.rsx = state.rsy;
        state.rsw = state.rsx;
        state.rsv = state.rsw;
        state.rsu = state.rsv;
        state.rst = state.rsu;
        state.rss = state.rst;
        state.rsr = state.rss;
        state.rsq = state.rsr;
        state.rsp = state.rsq;
        state.rso = state.rsp;
        state.rsn = state.rso;
        state.firstavgl = 0.0;
        state.firstdryl = state.firstavgl;
        state.firstavgr = 0.0;
        state.firstdryr = state.firstavgr;
        state
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_regen = params[0];
        let control_positin = params[1];
        let control_down_rez = params[2];
        let control_distnce = params[3];
        let control_dry_wet = params[4];
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let reg6n: f64 = (1.0 - f64::powf(1.0 - f64::from(control_regen), 3.0)) * 0.0078125;
        let regen_max: f64 = 0.0078125;
        let early_target = self.early.lengths_for(control_positin);
        let mut down_rez: f64 =
            f64::from(control_down_rez) * (overallscale / (overallscale + 0.99999)) / overallscale;
        down_rez = f64::min(f64::max(down_rez, 0.0005), 1.0 / overallscale);
        let bez_fraction: i32 = (1.0 / down_rez) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        down_rez = 0.99999999 / f64::from(bez_fraction);
        bez_trim = 1.0 - down_rez * bez_trim;
        let mut distance = f32::powf(control_distnce * 5.0f32, 2.0f32);
        let distance_steps: i32 = distance as i32;
        distance = (f64::from(distance) - f64::from(distance_steps)) as f32;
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
                let mut nonlin: f64 = 1.0
                    - f64::min(
                        f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)),
                        1.0,
                    );
                nonlin = 1.0 - nonlin * nonlin * nonlin;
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
                    if self.room_noise_r > f64::min(reg6n + nonlin * 0.0002, regen_max) {
                        self.room_noise_r -=
                            f64::abs(f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5)
                                * 7.629e-06;
                    } else {
                        self.room_noise_r +=
                            f64::abs(f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5)
                                * 7.629e-06;
                    }
                } else {
                    self.room_noise_r +=
                        (f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5) * 7.629e-06;
                }
                [input_sample_l, input_sample_r] = self.late.process(
                    [input_sample_l, input_sample_r],
                    self.room_noise_r,
                    0.015625,
                    Topology::FilteredConference {
                        noise: self.room_noise_l,
                    },
                );
                self.firstdryl = input_sample_l;
                input_sample_l += self.firstavgl;
                input_sample_l *= f64::from(0.5f32);
                self.firstavgl = input_sample_l;
                input_sample_l = self.firstdryl * f64::from(1.0f32 - distance)
                    + input_sample_l * f64::from(distance);
                self.firstdryr = input_sample_r;
                input_sample_r += self.firstavgr;
                input_sample_r *= f64::from(0.5f32);
                self.firstavgr = input_sample_r;
                input_sample_r = self.firstdryr * f64::from(1.0f32 - distance)
                    + input_sample_r * f64::from(distance);
                {
                    let selector = 25 - distance_steps;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        input_sample_l += self.lsz;
                        input_sample_l *= 0.5;
                        self.lsz = input_sample_l;
                        input_sample_r += self.rsz;
                        input_sample_r *= 0.5;
                        self.rsz = input_sample_r;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_l += self.lsy;
                        input_sample_l *= 0.5;
                        self.lsy = input_sample_l;
                        input_sample_r += self.rsy;
                        input_sample_r *= 0.5;
                        self.rsy = input_sample_r;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_l += self.lsx;
                        input_sample_l *= 0.5;
                        self.lsx = input_sample_l;
                        input_sample_r += self.rsx;
                        input_sample_r *= 0.5;
                        self.rsx = input_sample_r;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_l += self.lsw;
                        input_sample_l *= 0.5;
                        self.lsw = input_sample_l;
                        input_sample_r += self.rsw;
                        input_sample_r *= 0.5;
                        self.rsw = input_sample_r;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_l += self.lsv;
                        input_sample_l *= 0.5;
                        self.lsv = input_sample_l;
                        input_sample_r += self.rsv;
                        input_sample_r *= 0.5;
                        self.rsv = input_sample_r;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_l += self.lsu;
                        input_sample_l *= 0.5;
                        self.lsu = input_sample_l;
                        input_sample_r += self.rsu;
                        input_sample_r *= 0.5;
                        self.rsu = input_sample_r;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_l += self.lst;
                        input_sample_l *= 0.5;
                        self.lst = input_sample_l;
                        input_sample_r += self.rst;
                        input_sample_r *= 0.5;
                        self.rst = input_sample_r;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_l += self.lss;
                        input_sample_l *= 0.5;
                        self.lss = input_sample_l;
                        input_sample_r += self.rss;
                        input_sample_r *= 0.5;
                        self.rss = input_sample_r;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_l += self.lsr;
                        input_sample_l *= 0.5;
                        self.lsr = input_sample_l;
                        input_sample_r += self.rsr;
                        input_sample_r *= 0.5;
                        self.rsr = input_sample_r;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_l += self.lsq;
                        input_sample_l *= 0.5;
                        self.lsq = input_sample_l;
                        input_sample_r += self.rsq;
                        input_sample_r *= 0.5;
                        self.rsq = input_sample_r;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_l += self.lsp;
                        input_sample_l *= 0.5;
                        self.lsp = input_sample_l;
                        input_sample_r += self.rsp;
                        input_sample_r *= 0.5;
                        self.rsp = input_sample_r;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_l += self.lso;
                        input_sample_l *= 0.5;
                        self.lso = input_sample_l;
                        input_sample_r += self.rso;
                        input_sample_r *= 0.5;
                        self.rso = input_sample_r;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_l += self.lsn;
                        input_sample_l *= 0.5;
                        self.lsn = input_sample_l;
                        input_sample_r += self.rsn;
                        input_sample_r *= 0.5;
                        self.rsn = input_sample_r;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_l += self.lsm;
                        input_sample_l *= 0.5;
                        self.lsm = input_sample_l;
                        input_sample_r += self.rsm;
                        input_sample_r *= 0.5;
                        self.rsm = input_sample_r;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_l += self.lsl;
                        input_sample_l *= 0.5;
                        self.lsl = input_sample_l;
                        input_sample_r += self.rsl;
                        input_sample_r *= 0.5;
                        self.rsl = input_sample_r;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_l += self.lsk;
                        input_sample_l *= 0.5;
                        self.lsk = input_sample_l;
                        input_sample_r += self.rsk;
                        input_sample_r *= 0.5;
                        self.rsk = input_sample_r;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_l += self.lsj;
                        input_sample_l *= 0.5;
                        self.lsj = input_sample_l;
                        input_sample_r += self.rsj;
                        input_sample_r *= 0.5;
                        self.rsj = input_sample_r;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_l += self.lsi;
                        input_sample_l *= 0.5;
                        self.lsi = input_sample_l;
                        input_sample_r += self.rsi;
                        input_sample_r *= 0.5;
                        self.rsi = input_sample_r;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_l += self.lsh;
                        input_sample_l *= 0.5;
                        self.lsh = input_sample_l;
                        input_sample_r += self.rsh;
                        input_sample_r *= 0.5;
                        self.rsh = input_sample_r;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_l += self.lsg;
                        input_sample_l *= 0.5;
                        self.lsg = input_sample_l;
                        input_sample_r += self.rsg;
                        input_sample_r *= 0.5;
                        self.rsg = input_sample_r;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_l += self.lsf;
                        input_sample_l *= 0.5;
                        self.lsf = input_sample_l;
                        input_sample_r += self.rsf;
                        input_sample_r *= 0.5;
                        self.rsf = input_sample_r;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_l += self.lse;
                        input_sample_l *= 0.5;
                        self.lse = input_sample_l;
                        input_sample_r += self.rse;
                        input_sample_r *= 0.5;
                        self.rse = input_sample_r;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_l += self.lsd;
                        input_sample_l *= 0.5;
                        self.lsd = input_sample_l;
                        input_sample_r += self.rsd;
                        input_sample_r *= 0.5;
                        self.rsd = input_sample_r;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_l += self.lsc;
                        input_sample_l *= 0.5;
                        self.lsc = input_sample_l;
                        input_sample_r += self.rsc;
                        input_sample_r *= 0.5;
                        self.rsc = input_sample_r;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_l += self.lsb;
                        input_sample_l *= 0.5;
                        self.lsb = input_sample_l;
                        input_sample_r += self.rsb;
                        input_sample_r *= 0.5;
                        self.rsb = input_sample_r;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_l += self.lsa;
                        input_sample_l *= 0.5;
                        self.lsa = input_sample_l;
                        input_sample_r += self.rsa;
                        input_sample_r *= 0.5;
                        self.rsa = input_sample_r;
                    }
                }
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
            if self.prev_distance < distance_steps {
                {
                    let selector = self.prev_distance;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.lsa = f64::from(0.0f32);
                        self.rsa = self.lsa;
                        self.rs_a = input_sample_r;
                        self.ls_a = input_sample_l;
                    }
                    active |= selector == 1;
                    if active {
                        self.lsb = f64::from(0.0f32);
                        self.rsb = self.lsb;
                        self.rs_b = input_sample_r;
                        self.ls_b = input_sample_l;
                    }
                    active |= selector == 2;
                    if active {
                        self.lsc = f64::from(0.0f32);
                        self.rsc = self.lsc;
                        self.rs_c = input_sample_r;
                        self.ls_c = input_sample_l;
                    }
                    active |= selector == 3;
                    if active {
                        self.lsd = f64::from(0.0f32);
                        self.rsd = self.lsd;
                        self.rs_d = input_sample_r;
                        self.ls_d = input_sample_l;
                    }
                    active |= selector == 4;
                    if active {
                        self.lse = f64::from(0.0f32);
                        self.rse = self.lse;
                        self.rs_e = input_sample_r;
                        self.ls_e = input_sample_l;
                    }
                    active |= selector == 5;
                    if active {
                        self.lsf = f64::from(0.0f32);
                        self.rsf = self.lsf;
                        self.rs_f = input_sample_r;
                        self.ls_f = input_sample_l;
                    }
                    active |= selector == 6;
                    if active {
                        self.lsg = f64::from(0.0f32);
                        self.rsg = self.lsg;
                        self.rs_g = input_sample_r;
                        self.ls_g = input_sample_l;
                    }
                    active |= selector == 7;
                    if active {
                        self.lsh = f64::from(0.0f32);
                        self.rsh = self.lsh;
                        self.rs_h = input_sample_r;
                        self.ls_h = input_sample_l;
                    }
                    active |= selector == 8;
                    if active {
                        self.lsi = f64::from(0.0f32);
                        self.rsi = self.lsi;
                        self.rs_i = input_sample_r;
                        self.ls_i = input_sample_l;
                    }
                    active |= selector == 9;
                    if active {
                        self.lsj = f64::from(0.0f32);
                        self.rsj = self.lsj;
                        self.rs_j = input_sample_r;
                        self.ls_j = input_sample_l;
                    }
                    active |= selector == 10;
                    if active {
                        self.lsk = f64::from(0.0f32);
                        self.rsk = self.lsk;
                        self.rs_k = input_sample_r;
                        self.ls_k = input_sample_l;
                    }
                    active |= selector == 11;
                    if active {
                        self.lsl = f64::from(0.0f32);
                        self.rsl = self.lsl;
                        self.rs_l = input_sample_r;
                        self.ls_l = input_sample_l;
                    }
                    active |= selector == 12;
                    if active {
                        self.lsm = f64::from(0.0f32);
                        self.rsm = self.lsm;
                        self.rs_m = input_sample_r;
                        self.ls_m = input_sample_l;
                    }
                    active |= selector == 13;
                    if active {
                        self.lsn = f64::from(0.0f32);
                        self.rsn = self.lsn;
                        self.rs_n = input_sample_r;
                        self.ls_n = input_sample_l;
                    }
                    active |= selector == 14;
                    if active {
                        self.lso = f64::from(0.0f32);
                        self.rso = self.lso;
                        self.rs_o = input_sample_r;
                        self.ls_o = input_sample_l;
                    }
                    active |= selector == 15;
                    if active {
                        self.lsp = f64::from(0.0f32);
                        self.rsp = self.lsp;
                        self.rs_p = input_sample_r;
                        self.ls_p = input_sample_l;
                    }
                    active |= selector == 16;
                    if active {
                        self.lsq = f64::from(0.0f32);
                        self.rsq = self.lsq;
                        self.rs_q = input_sample_r;
                        self.ls_q = input_sample_l;
                    }
                    active |= selector == 17;
                    if active {
                        self.lsr = f64::from(0.0f32);
                        self.rsr = self.lsr;
                        self.rs_r = input_sample_r;
                        self.ls_r = input_sample_l;
                    }
                    active |= selector == 18;
                    if active {
                        self.lss = f64::from(0.0f32);
                        self.rss = self.lss;
                        self.rs_s = input_sample_r;
                        self.ls_s = input_sample_l;
                    }
                    active |= selector == 19;
                    if active {
                        self.lst = f64::from(0.0f32);
                        self.rst = self.lst;
                        self.rs_t = input_sample_r;
                        self.ls_t = input_sample_l;
                    }
                    active |= selector == 20;
                    if active {
                        self.lsu = f64::from(0.0f32);
                        self.rsu = self.lsu;
                        self.rs_u = input_sample_r;
                        self.ls_u = input_sample_l;
                    }
                    active |= selector == 21;
                    if active {
                        self.lsv = f64::from(0.0f32);
                        self.rsv = self.lsv;
                        self.rs_v = input_sample_r;
                        self.ls_v = input_sample_l;
                    }
                    active |= selector == 22;
                    if active {
                        self.lsw = f64::from(0.0f32);
                        self.rsw = self.lsw;
                        self.rs_w = input_sample_r;
                        self.ls_w = input_sample_l;
                    }
                    active |= selector == 23;
                    if active {
                        self.lsx = f64::from(0.0f32);
                        self.rsx = self.lsx;
                        self.rs_x = input_sample_r;
                        self.ls_x = input_sample_l;
                    }
                    active |= selector == 24;
                    if active {
                        self.lsy = f64::from(0.0f32);
                        self.rsy = self.lsy;
                        self.rs_y = input_sample_r;
                        self.ls_y = input_sample_l;
                    }
                    active |= selector == 25;
                    if active {
                        self.lsz = f64::from(0.0f32);
                        self.rsz = self.lsz;
                        self.rs_z = input_sample_r;
                        self.ls_z = input_sample_l;
                    }
                }
                self.prev_distance = distance_steps;
            }
            self.first_dry_l = input_sample_l;
            input_sample_l += self.first_avg_l;
            input_sample_l *= f64::from(0.5f32);
            self.first_avg_l = input_sample_l;
            input_sample_l = self.first_dry_l * f64::from(1.0f32 - distance)
                + input_sample_l * f64::from(distance);
            self.first_dry_r = input_sample_r;
            input_sample_r += self.first_avg_r;
            input_sample_r *= f64::from(0.5f32);
            self.first_avg_r = input_sample_r;
            input_sample_r = self.first_dry_r * f64::from(1.0f32 - distance)
                + input_sample_r * f64::from(distance);
            {
                let selector = 25 - distance_steps;
                let mut active = false;
                active |= selector == 0;
                if active {
                    input_sample_l += self.ls_z;
                    input_sample_l *= 0.5;
                    self.ls_z = input_sample_l;
                    input_sample_r += self.rs_z;
                    input_sample_r *= 0.5;
                    self.rs_z = input_sample_r;
                }
                active |= selector == 1;
                if active {
                    input_sample_l += self.ls_y;
                    input_sample_l *= 0.5;
                    self.ls_y = input_sample_l;
                    input_sample_r += self.rs_y;
                    input_sample_r *= 0.5;
                    self.rs_y = input_sample_r;
                }
                active |= selector == 2;
                if active {
                    input_sample_l += self.ls_x;
                    input_sample_l *= 0.5;
                    self.ls_x = input_sample_l;
                    input_sample_r += self.rs_x;
                    input_sample_r *= 0.5;
                    self.rs_x = input_sample_r;
                }
                active |= selector == 3;
                if active {
                    input_sample_l += self.ls_w;
                    input_sample_l *= 0.5;
                    self.ls_w = input_sample_l;
                    input_sample_r += self.rs_w;
                    input_sample_r *= 0.5;
                    self.rs_w = input_sample_r;
                }
                active |= selector == 4;
                if active {
                    input_sample_l += self.ls_v;
                    input_sample_l *= 0.5;
                    self.ls_v = input_sample_l;
                    input_sample_r += self.rs_v;
                    input_sample_r *= 0.5;
                    self.rs_v = input_sample_r;
                }
                active |= selector == 5;
                if active {
                    input_sample_l += self.ls_u;
                    input_sample_l *= 0.5;
                    self.ls_u = input_sample_l;
                    input_sample_r += self.rs_u;
                    input_sample_r *= 0.5;
                    self.rs_u = input_sample_r;
                }
                active |= selector == 6;
                if active {
                    input_sample_l += self.ls_t;
                    input_sample_l *= 0.5;
                    self.ls_t = input_sample_l;
                    input_sample_r += self.rs_t;
                    input_sample_r *= 0.5;
                    self.rs_t = input_sample_r;
                }
                active |= selector == 7;
                if active {
                    input_sample_l += self.ls_s;
                    input_sample_l *= 0.5;
                    self.ls_s = input_sample_l;
                    input_sample_r += self.rs_s;
                    input_sample_r *= 0.5;
                    self.rs_s = input_sample_r;
                }
                active |= selector == 8;
                if active {
                    input_sample_l += self.ls_r;
                    input_sample_l *= 0.5;
                    self.ls_r = input_sample_l;
                    input_sample_r += self.rs_r;
                    input_sample_r *= 0.5;
                    self.rs_r = input_sample_r;
                }
                active |= selector == 9;
                if active {
                    input_sample_l += self.ls_q;
                    input_sample_l *= 0.5;
                    self.ls_q = input_sample_l;
                    input_sample_r += self.rs_q;
                    input_sample_r *= 0.5;
                    self.rs_q = input_sample_r;
                }
                active |= selector == 10;
                if active {
                    input_sample_l += self.ls_p;
                    input_sample_l *= 0.5;
                    self.ls_p = input_sample_l;
                    input_sample_r += self.rs_p;
                    input_sample_r *= 0.5;
                    self.rs_p = input_sample_r;
                }
                active |= selector == 11;
                if active {
                    input_sample_l += self.ls_o;
                    input_sample_l *= 0.5;
                    self.ls_o = input_sample_l;
                    input_sample_r += self.rs_o;
                    input_sample_r *= 0.5;
                    self.rs_o = input_sample_r;
                }
                active |= selector == 12;
                if active {
                    input_sample_l += self.ls_n;
                    input_sample_l *= 0.5;
                    self.ls_n = input_sample_l;
                    input_sample_r += self.rs_n;
                    input_sample_r *= 0.5;
                    self.rs_n = input_sample_r;
                }
                active |= selector == 13;
                if active {
                    input_sample_l += self.ls_m;
                    input_sample_l *= 0.5;
                    self.ls_m = input_sample_l;
                    input_sample_r += self.rs_m;
                    input_sample_r *= 0.5;
                    self.rs_m = input_sample_r;
                }
                active |= selector == 14;
                if active {
                    input_sample_l += self.ls_l;
                    input_sample_l *= 0.5;
                    self.ls_l = input_sample_l;
                    input_sample_r += self.rs_l;
                    input_sample_r *= 0.5;
                    self.rs_l = input_sample_r;
                }
                active |= selector == 15;
                if active {
                    input_sample_l += self.ls_k;
                    input_sample_l *= 0.5;
                    self.ls_k = input_sample_l;
                    input_sample_r += self.rs_k;
                    input_sample_r *= 0.5;
                    self.rs_k = input_sample_r;
                }
                active |= selector == 16;
                if active {
                    input_sample_l += self.ls_j;
                    input_sample_l *= 0.5;
                    self.ls_j = input_sample_l;
                    input_sample_r += self.rs_j;
                    input_sample_r *= 0.5;
                    self.rs_j = input_sample_r;
                }
                active |= selector == 17;
                if active {
                    input_sample_l += self.ls_i;
                    input_sample_l *= 0.5;
                    self.ls_i = input_sample_l;
                    input_sample_r += self.rs_i;
                    input_sample_r *= 0.5;
                    self.rs_i = input_sample_r;
                }
                active |= selector == 18;
                if active {
                    input_sample_l += self.ls_h;
                    input_sample_l *= 0.5;
                    self.ls_h = input_sample_l;
                    input_sample_r += self.rs_h;
                    input_sample_r *= 0.5;
                    self.rs_h = input_sample_r;
                }
                active |= selector == 19;
                if active {
                    input_sample_l += self.ls_g;
                    input_sample_l *= 0.5;
                    self.ls_g = input_sample_l;
                    input_sample_r += self.rs_g;
                    input_sample_r *= 0.5;
                    self.rs_g = input_sample_r;
                }
                active |= selector == 20;
                if active {
                    input_sample_l += self.ls_f;
                    input_sample_l *= 0.5;
                    self.ls_f = input_sample_l;
                    input_sample_r += self.rs_f;
                    input_sample_r *= 0.5;
                    self.rs_f = input_sample_r;
                }
                active |= selector == 21;
                if active {
                    input_sample_l += self.ls_e;
                    input_sample_l *= 0.5;
                    self.ls_e = input_sample_l;
                    input_sample_r += self.rs_e;
                    input_sample_r *= 0.5;
                    self.rs_e = input_sample_r;
                }
                active |= selector == 22;
                if active {
                    input_sample_l += self.ls_d;
                    input_sample_l *= 0.5;
                    self.ls_d = input_sample_l;
                    input_sample_r += self.rs_d;
                    input_sample_r *= 0.5;
                    self.rs_d = input_sample_r;
                }
                active |= selector == 23;
                if active {
                    input_sample_l += self.ls_c;
                    input_sample_l *= 0.5;
                    self.ls_c = input_sample_l;
                    input_sample_r += self.rs_c;
                    input_sample_r *= 0.5;
                    self.rs_c = input_sample_r;
                }
                active |= selector == 24;
                if active {
                    input_sample_l += self.ls_b;
                    input_sample_l *= 0.5;
                    self.ls_b = input_sample_l;
                    input_sample_r += self.rs_b;
                    input_sample_r *= 0.5;
                    self.rs_b = input_sample_r;
                }
                active |= selector == 25;
                if active {
                    input_sample_l += self.ls_a;
                    input_sample_l *= 0.5;
                    self.ls_a = input_sample_l;
                    input_sample_r += self.rs_a;
                    input_sample_r *= 0.5;
                    self.rs_a = input_sample_r;
                }
            }
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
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
        let control_regen = params[0];
        let control_positin = params[1];
        let control_down_rez = params[2];
        let control_distnce = params[3];
        let control_dry_wet = params[4];
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let reg6n: f64 = (1.0 - f64::powf(1.0 - f64::from(control_regen), 3.0)) * 0.0078125;
        let regen_max: f64 = 0.0078125;
        let early_target = self.early.lengths_for(control_positin);
        let mut down_rez: f64 =
            f64::from(control_down_rez) * (overallscale / (overallscale + 0.99999)) / overallscale;
        down_rez = f64::min(f64::max(down_rez, 0.0005), 1.0 / overallscale);
        let bez_fraction: i32 = (1.0 / down_rez) as i32;
        let mut bez_trim: f64 = f64::from(bez_fraction) / (f64::from(bez_fraction) + 1.0);
        down_rez = 0.99999999 / f64::from(bez_fraction);
        bez_trim = 1.0 - down_rez * bez_trim;
        let mut distance: f64 = f64::from(f32::powf(control_distnce * 5.0f32, 2.0f32));
        let distance_steps: i32 = distance as i32;
        distance -= f64::from(distance_steps);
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
                let mut nonlin: f64 = 1.0
                    - f64::min(
                        f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)),
                        1.0,
                    );
                nonlin = 1.0 - nonlin * nonlin * nonlin;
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
                    if self.room_noise_r > f64::min(reg6n + nonlin * 0.0002, regen_max) {
                        self.room_noise_r -=
                            f64::abs(f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5)
                                * 7.629e-06;
                    } else {
                        self.room_noise_r +=
                            f64::abs(f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5)
                                * 7.629e-06;
                    }
                } else {
                    self.room_noise_r +=
                        (f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5) * 7.629e-06;
                }
                [input_sample_l, input_sample_r] = self.late.process(
                    [input_sample_l, input_sample_r],
                    self.room_noise_r,
                    0.015625,
                    Topology::FilteredConference {
                        noise: self.room_noise_l,
                    },
                );
                self.firstdryl = input_sample_l;
                input_sample_l += self.firstavgl;
                input_sample_l *= f64::from(0.5f32);
                self.firstavgl = input_sample_l;
                input_sample_l =
                    self.firstdryl * (f64::from(1.0f32) - distance) + input_sample_l * distance;
                self.firstdryr = input_sample_r;
                input_sample_r += self.firstavgr;
                input_sample_r *= f64::from(0.5f32);
                self.firstavgr = input_sample_r;
                input_sample_r =
                    self.firstdryr * (f64::from(1.0f32) - distance) + input_sample_r * distance;
                {
                    let selector = 25 - distance_steps;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        input_sample_l += self.lsz;
                        input_sample_l *= 0.5;
                        self.lsz = input_sample_l;
                        input_sample_r += self.rsz;
                        input_sample_r *= 0.5;
                        self.rsz = input_sample_r;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_l += self.lsy;
                        input_sample_l *= 0.5;
                        self.lsy = input_sample_l;
                        input_sample_r += self.rsy;
                        input_sample_r *= 0.5;
                        self.rsy = input_sample_r;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_l += self.lsx;
                        input_sample_l *= 0.5;
                        self.lsx = input_sample_l;
                        input_sample_r += self.rsx;
                        input_sample_r *= 0.5;
                        self.rsx = input_sample_r;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_l += self.lsw;
                        input_sample_l *= 0.5;
                        self.lsw = input_sample_l;
                        input_sample_r += self.rsw;
                        input_sample_r *= 0.5;
                        self.rsw = input_sample_r;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_l += self.lsv;
                        input_sample_l *= 0.5;
                        self.lsv = input_sample_l;
                        input_sample_r += self.rsv;
                        input_sample_r *= 0.5;
                        self.rsv = input_sample_r;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_l += self.lsu;
                        input_sample_l *= 0.5;
                        self.lsu = input_sample_l;
                        input_sample_r += self.rsu;
                        input_sample_r *= 0.5;
                        self.rsu = input_sample_r;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_l += self.lst;
                        input_sample_l *= 0.5;
                        self.lst = input_sample_l;
                        input_sample_r += self.rst;
                        input_sample_r *= 0.5;
                        self.rst = input_sample_r;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_l += self.lss;
                        input_sample_l *= 0.5;
                        self.lss = input_sample_l;
                        input_sample_r += self.rss;
                        input_sample_r *= 0.5;
                        self.rss = input_sample_r;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_l += self.lsr;
                        input_sample_l *= 0.5;
                        self.lsr = input_sample_l;
                        input_sample_r += self.rsr;
                        input_sample_r *= 0.5;
                        self.rsr = input_sample_r;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_l += self.lsq;
                        input_sample_l *= 0.5;
                        self.lsq = input_sample_l;
                        input_sample_r += self.rsq;
                        input_sample_r *= 0.5;
                        self.rsq = input_sample_r;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_l += self.lsp;
                        input_sample_l *= 0.5;
                        self.lsp = input_sample_l;
                        input_sample_r += self.rsp;
                        input_sample_r *= 0.5;
                        self.rsp = input_sample_r;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_l += self.lso;
                        input_sample_l *= 0.5;
                        self.lso = input_sample_l;
                        input_sample_r += self.rso;
                        input_sample_r *= 0.5;
                        self.rso = input_sample_r;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_l += self.lsn;
                        input_sample_l *= 0.5;
                        self.lsn = input_sample_l;
                        input_sample_r += self.rsn;
                        input_sample_r *= 0.5;
                        self.rsn = input_sample_r;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_l += self.lsm;
                        input_sample_l *= 0.5;
                        self.lsm = input_sample_l;
                        input_sample_r += self.rsm;
                        input_sample_r *= 0.5;
                        self.rsm = input_sample_r;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_l += self.lsl;
                        input_sample_l *= 0.5;
                        self.lsl = input_sample_l;
                        input_sample_r += self.rsl;
                        input_sample_r *= 0.5;
                        self.rsl = input_sample_r;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_l += self.lsk;
                        input_sample_l *= 0.5;
                        self.lsk = input_sample_l;
                        input_sample_r += self.rsk;
                        input_sample_r *= 0.5;
                        self.rsk = input_sample_r;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_l += self.lsj;
                        input_sample_l *= 0.5;
                        self.lsj = input_sample_l;
                        input_sample_r += self.rsj;
                        input_sample_r *= 0.5;
                        self.rsj = input_sample_r;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_l += self.lsi;
                        input_sample_l *= 0.5;
                        self.lsi = input_sample_l;
                        input_sample_r += self.rsi;
                        input_sample_r *= 0.5;
                        self.rsi = input_sample_r;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_l += self.lsh;
                        input_sample_l *= 0.5;
                        self.lsh = input_sample_l;
                        input_sample_r += self.rsh;
                        input_sample_r *= 0.5;
                        self.rsh = input_sample_r;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_l += self.lsg;
                        input_sample_l *= 0.5;
                        self.lsg = input_sample_l;
                        input_sample_r += self.rsg;
                        input_sample_r *= 0.5;
                        self.rsg = input_sample_r;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_l += self.lsf;
                        input_sample_l *= 0.5;
                        self.lsf = input_sample_l;
                        input_sample_r += self.rsf;
                        input_sample_r *= 0.5;
                        self.rsf = input_sample_r;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_l += self.lse;
                        input_sample_l *= 0.5;
                        self.lse = input_sample_l;
                        input_sample_r += self.rse;
                        input_sample_r *= 0.5;
                        self.rse = input_sample_r;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_l += self.lsd;
                        input_sample_l *= 0.5;
                        self.lsd = input_sample_l;
                        input_sample_r += self.rsd;
                        input_sample_r *= 0.5;
                        self.rsd = input_sample_r;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_l += self.lsc;
                        input_sample_l *= 0.5;
                        self.lsc = input_sample_l;
                        input_sample_r += self.rsc;
                        input_sample_r *= 0.5;
                        self.rsc = input_sample_r;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_l += self.lsb;
                        input_sample_l *= 0.5;
                        self.lsb = input_sample_l;
                        input_sample_r += self.rsb;
                        input_sample_r *= 0.5;
                        self.rsb = input_sample_r;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_l += self.lsa;
                        input_sample_l *= 0.5;
                        self.lsa = input_sample_l;
                        input_sample_r += self.rsa;
                        input_sample_r *= 0.5;
                        self.rsa = input_sample_r;
                    }
                }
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
            if self.prev_distance < distance_steps {
                {
                    let selector = self.prev_distance;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.lsa = f64::from(0.0f32);
                        self.rsa = self.lsa;
                        self.rs_a = input_sample_r;
                        self.ls_a = input_sample_l;
                    }
                    active |= selector == 1;
                    if active {
                        self.lsb = f64::from(0.0f32);
                        self.rsb = self.lsb;
                        self.rs_b = input_sample_r;
                        self.ls_b = input_sample_l;
                    }
                    active |= selector == 2;
                    if active {
                        self.lsc = f64::from(0.0f32);
                        self.rsc = self.lsc;
                        self.rs_c = input_sample_r;
                        self.ls_c = input_sample_l;
                    }
                    active |= selector == 3;
                    if active {
                        self.lsd = f64::from(0.0f32);
                        self.rsd = self.lsd;
                        self.rs_d = input_sample_r;
                        self.ls_d = input_sample_l;
                    }
                    active |= selector == 4;
                    if active {
                        self.lse = f64::from(0.0f32);
                        self.rse = self.lse;
                        self.rs_e = input_sample_r;
                        self.ls_e = input_sample_l;
                    }
                    active |= selector == 5;
                    if active {
                        self.lsf = f64::from(0.0f32);
                        self.rsf = self.lsf;
                        self.rs_f = input_sample_r;
                        self.ls_f = input_sample_l;
                    }
                    active |= selector == 6;
                    if active {
                        self.lsg = f64::from(0.0f32);
                        self.rsg = self.lsg;
                        self.rs_g = input_sample_r;
                        self.ls_g = input_sample_l;
                    }
                    active |= selector == 7;
                    if active {
                        self.lsh = f64::from(0.0f32);
                        self.rsh = self.lsh;
                        self.rs_h = input_sample_r;
                        self.ls_h = input_sample_l;
                    }
                    active |= selector == 8;
                    if active {
                        self.lsi = f64::from(0.0f32);
                        self.rsi = self.lsi;
                        self.rs_i = input_sample_r;
                        self.ls_i = input_sample_l;
                    }
                    active |= selector == 9;
                    if active {
                        self.lsj = f64::from(0.0f32);
                        self.rsj = self.lsj;
                        self.rs_j = input_sample_r;
                        self.ls_j = input_sample_l;
                    }
                    active |= selector == 10;
                    if active {
                        self.lsk = f64::from(0.0f32);
                        self.rsk = self.lsk;
                        self.rs_k = input_sample_r;
                        self.ls_k = input_sample_l;
                    }
                    active |= selector == 11;
                    if active {
                        self.lsl = f64::from(0.0f32);
                        self.rsl = self.lsl;
                        self.rs_l = input_sample_r;
                        self.ls_l = input_sample_l;
                    }
                    active |= selector == 12;
                    if active {
                        self.lsm = f64::from(0.0f32);
                        self.rsm = self.lsm;
                        self.rs_m = input_sample_r;
                        self.ls_m = input_sample_l;
                    }
                    active |= selector == 13;
                    if active {
                        self.lsn = f64::from(0.0f32);
                        self.rsn = self.lsn;
                        self.rs_n = input_sample_r;
                        self.ls_n = input_sample_l;
                    }
                    active |= selector == 14;
                    if active {
                        self.lso = f64::from(0.0f32);
                        self.rso = self.lso;
                        self.rs_o = input_sample_r;
                        self.ls_o = input_sample_l;
                    }
                    active |= selector == 15;
                    if active {
                        self.lsp = f64::from(0.0f32);
                        self.rsp = self.lsp;
                        self.rs_p = input_sample_r;
                        self.ls_p = input_sample_l;
                    }
                    active |= selector == 16;
                    if active {
                        self.lsq = f64::from(0.0f32);
                        self.rsq = self.lsq;
                        self.rs_q = input_sample_r;
                        self.ls_q = input_sample_l;
                    }
                    active |= selector == 17;
                    if active {
                        self.lsr = f64::from(0.0f32);
                        self.rsr = self.lsr;
                        self.rs_r = input_sample_r;
                        self.ls_r = input_sample_l;
                    }
                    active |= selector == 18;
                    if active {
                        self.lss = f64::from(0.0f32);
                        self.rss = self.lss;
                        self.rs_s = input_sample_r;
                        self.ls_s = input_sample_l;
                    }
                    active |= selector == 19;
                    if active {
                        self.lst = f64::from(0.0f32);
                        self.rst = self.lst;
                        self.rs_t = input_sample_r;
                        self.ls_t = input_sample_l;
                    }
                    active |= selector == 20;
                    if active {
                        self.lsu = f64::from(0.0f32);
                        self.rsu = self.lsu;
                        self.rs_u = input_sample_r;
                        self.ls_u = input_sample_l;
                    }
                    active |= selector == 21;
                    if active {
                        self.lsv = f64::from(0.0f32);
                        self.rsv = self.lsv;
                        self.rs_v = input_sample_r;
                        self.ls_v = input_sample_l;
                    }
                    active |= selector == 22;
                    if active {
                        self.lsw = f64::from(0.0f32);
                        self.rsw = self.lsw;
                        self.rs_w = input_sample_r;
                        self.ls_w = input_sample_l;
                    }
                    active |= selector == 23;
                    if active {
                        self.lsx = f64::from(0.0f32);
                        self.rsx = self.lsx;
                        self.rs_x = input_sample_r;
                        self.ls_x = input_sample_l;
                    }
                    active |= selector == 24;
                    if active {
                        self.lsy = f64::from(0.0f32);
                        self.rsy = self.lsy;
                        self.rs_y = input_sample_r;
                        self.ls_y = input_sample_l;
                    }
                    active |= selector == 25;
                    if active {
                        self.lsz = f64::from(0.0f32);
                        self.rsz = self.lsz;
                        self.rs_z = input_sample_r;
                        self.ls_z = input_sample_l;
                    }
                }
                self.prev_distance = distance_steps;
            }
            self.first_dry_l = input_sample_l;
            input_sample_l += self.first_avg_l;
            input_sample_l *= f64::from(0.5f32);
            self.first_avg_l = input_sample_l;
            input_sample_l =
                self.first_dry_l * (f64::from(1.0f32) - distance) + input_sample_l * distance;
            self.first_dry_r = input_sample_r;
            input_sample_r += self.first_avg_r;
            input_sample_r *= f64::from(0.5f32);
            self.first_avg_r = input_sample_r;
            input_sample_r =
                self.first_dry_r * (f64::from(1.0f32) - distance) + input_sample_r * distance;
            {
                let selector = 25 - distance_steps;
                let mut active = false;
                active |= selector == 0;
                if active {
                    input_sample_l += self.ls_z;
                    input_sample_l *= 0.5;
                    self.ls_z = input_sample_l;
                    input_sample_r += self.rs_z;
                    input_sample_r *= 0.5;
                    self.rs_z = input_sample_r;
                }
                active |= selector == 1;
                if active {
                    input_sample_l += self.ls_y;
                    input_sample_l *= 0.5;
                    self.ls_y = input_sample_l;
                    input_sample_r += self.rs_y;
                    input_sample_r *= 0.5;
                    self.rs_y = input_sample_r;
                }
                active |= selector == 2;
                if active {
                    input_sample_l += self.ls_x;
                    input_sample_l *= 0.5;
                    self.ls_x = input_sample_l;
                    input_sample_r += self.rs_x;
                    input_sample_r *= 0.5;
                    self.rs_x = input_sample_r;
                }
                active |= selector == 3;
                if active {
                    input_sample_l += self.ls_w;
                    input_sample_l *= 0.5;
                    self.ls_w = input_sample_l;
                    input_sample_r += self.rs_w;
                    input_sample_r *= 0.5;
                    self.rs_w = input_sample_r;
                }
                active |= selector == 4;
                if active {
                    input_sample_l += self.ls_v;
                    input_sample_l *= 0.5;
                    self.ls_v = input_sample_l;
                    input_sample_r += self.rs_v;
                    input_sample_r *= 0.5;
                    self.rs_v = input_sample_r;
                }
                active |= selector == 5;
                if active {
                    input_sample_l += self.ls_u;
                    input_sample_l *= 0.5;
                    self.ls_u = input_sample_l;
                    input_sample_r += self.rs_u;
                    input_sample_r *= 0.5;
                    self.rs_u = input_sample_r;
                }
                active |= selector == 6;
                if active {
                    input_sample_l += self.ls_t;
                    input_sample_l *= 0.5;
                    self.ls_t = input_sample_l;
                    input_sample_r += self.rs_t;
                    input_sample_r *= 0.5;
                    self.rs_t = input_sample_r;
                }
                active |= selector == 7;
                if active {
                    input_sample_l += self.ls_s;
                    input_sample_l *= 0.5;
                    self.ls_s = input_sample_l;
                    input_sample_r += self.rs_s;
                    input_sample_r *= 0.5;
                    self.rs_s = input_sample_r;
                }
                active |= selector == 8;
                if active {
                    input_sample_l += self.ls_r;
                    input_sample_l *= 0.5;
                    self.ls_r = input_sample_l;
                    input_sample_r += self.rs_r;
                    input_sample_r *= 0.5;
                    self.rs_r = input_sample_r;
                }
                active |= selector == 9;
                if active {
                    input_sample_l += self.ls_q;
                    input_sample_l *= 0.5;
                    self.ls_q = input_sample_l;
                    input_sample_r += self.rs_q;
                    input_sample_r *= 0.5;
                    self.rs_q = input_sample_r;
                }
                active |= selector == 10;
                if active {
                    input_sample_l += self.ls_p;
                    input_sample_l *= 0.5;
                    self.ls_p = input_sample_l;
                    input_sample_r += self.rs_p;
                    input_sample_r *= 0.5;
                    self.rs_p = input_sample_r;
                }
                active |= selector == 11;
                if active {
                    input_sample_l += self.ls_o;
                    input_sample_l *= 0.5;
                    self.ls_o = input_sample_l;
                    input_sample_r += self.rs_o;
                    input_sample_r *= 0.5;
                    self.rs_o = input_sample_r;
                }
                active |= selector == 12;
                if active {
                    input_sample_l += self.ls_n;
                    input_sample_l *= 0.5;
                    self.ls_n = input_sample_l;
                    input_sample_r += self.rs_n;
                    input_sample_r *= 0.5;
                    self.rs_n = input_sample_r;
                }
                active |= selector == 13;
                if active {
                    input_sample_l += self.ls_m;
                    input_sample_l *= 0.5;
                    self.ls_m = input_sample_l;
                    input_sample_r += self.rs_m;
                    input_sample_r *= 0.5;
                    self.rs_m = input_sample_r;
                }
                active |= selector == 14;
                if active {
                    input_sample_l += self.ls_l;
                    input_sample_l *= 0.5;
                    self.ls_l = input_sample_l;
                    input_sample_r += self.rs_l;
                    input_sample_r *= 0.5;
                    self.rs_l = input_sample_r;
                }
                active |= selector == 15;
                if active {
                    input_sample_l += self.ls_k;
                    input_sample_l *= 0.5;
                    self.ls_k = input_sample_l;
                    input_sample_r += self.rs_k;
                    input_sample_r *= 0.5;
                    self.rs_k = input_sample_r;
                }
                active |= selector == 16;
                if active {
                    input_sample_l += self.ls_j;
                    input_sample_l *= 0.5;
                    self.ls_j = input_sample_l;
                    input_sample_r += self.rs_j;
                    input_sample_r *= 0.5;
                    self.rs_j = input_sample_r;
                }
                active |= selector == 17;
                if active {
                    input_sample_l += self.ls_i;
                    input_sample_l *= 0.5;
                    self.ls_i = input_sample_l;
                    input_sample_r += self.rs_i;
                    input_sample_r *= 0.5;
                    self.rs_i = input_sample_r;
                }
                active |= selector == 18;
                if active {
                    input_sample_l += self.ls_h;
                    input_sample_l *= 0.5;
                    self.ls_h = input_sample_l;
                    input_sample_r += self.rs_h;
                    input_sample_r *= 0.5;
                    self.rs_h = input_sample_r;
                }
                active |= selector == 19;
                if active {
                    input_sample_l += self.ls_g;
                    input_sample_l *= 0.5;
                    self.ls_g = input_sample_l;
                    input_sample_r += self.rs_g;
                    input_sample_r *= 0.5;
                    self.rs_g = input_sample_r;
                }
                active |= selector == 20;
                if active {
                    input_sample_l += self.ls_f;
                    input_sample_l *= 0.5;
                    self.ls_f = input_sample_l;
                    input_sample_r += self.rs_f;
                    input_sample_r *= 0.5;
                    self.rs_f = input_sample_r;
                }
                active |= selector == 21;
                if active {
                    input_sample_l += self.ls_e;
                    input_sample_l *= 0.5;
                    self.ls_e = input_sample_l;
                    input_sample_r += self.rs_e;
                    input_sample_r *= 0.5;
                    self.rs_e = input_sample_r;
                }
                active |= selector == 22;
                if active {
                    input_sample_l += self.ls_d;
                    input_sample_l *= 0.5;
                    self.ls_d = input_sample_l;
                    input_sample_r += self.rs_d;
                    input_sample_r *= 0.5;
                    self.rs_d = input_sample_r;
                }
                active |= selector == 23;
                if active {
                    input_sample_l += self.ls_c;
                    input_sample_l *= 0.5;
                    self.ls_c = input_sample_l;
                    input_sample_r += self.rs_c;
                    input_sample_r *= 0.5;
                    self.rs_c = input_sample_r;
                }
                active |= selector == 24;
                if active {
                    input_sample_l += self.ls_b;
                    input_sample_l *= 0.5;
                    self.ls_b = input_sample_l;
                    input_sample_r += self.rs_b;
                    input_sample_r *= 0.5;
                    self.rs_b = input_sample_r;
                }
                active |= selector == 25;
                if active {
                    input_sample_l += self.ls_a;
                    input_sample_l *= 0.5;
                    self.ls_a = input_sample_l;
                    input_sample_r += self.rs_a;
                    input_sample_r *= 0.5;
                    self.rs_a = input_sample_r;
                }
            }
            input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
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
