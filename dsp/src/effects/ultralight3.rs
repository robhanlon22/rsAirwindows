//! Ultralight3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ultralight3",
    "rsutl3",
    &[
        Parameter::new("Damping", 0.3).curve(|x| (x * 9.99).trunc()),
        Parameter::new("UnSolid", 0.0).curve(|x| (x * 4.99).trunc()),
        Parameter::new("UnReflc", 0.0).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predlay", 0.0).curve(|x| (x * 998.0).trunc()),
        Parameter::new("Dry/Wet", 0.5),
        Parameter::new("Frnt/Bk", 0.0),
        Parameter::new("Bot/Top", 0.0),
        Parameter::new("Distnce", 0.0),
    ],
);

const D4_A: i32 = 1626;
const D4_B: i32 = 650;
const D4_C: i32 = 470;
const D4_D: i32 = 47;
const D4_E: i32 = 1149;
const D4_F: i32 = 575;
const D4_G: i32 = 456;
const D4_H: i32 = 52;
const D4_I: i32 = 1756;
const D4_J: i32 = 888;
const D4_K: i32 = 173;
const D4_L: i32 = 49;
const D4_M: i32 = 1798;
const D4_N: i32 = 776;
const D4_O: i32 = 152;
const D4_P: i32 = 21;
const PRIME: [i32; 999] = [
    3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
    101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191, 193,
    197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281, 283, 293, 307,
    311, 313, 317, 331, 337, 347, 349, 353, 359, 367, 373, 379, 383, 389, 397, 401, 409, 419, 421,
    431, 433, 439, 443, 449, 457, 461, 463, 467, 479, 487, 491, 499, 503, 509, 521, 523, 541, 547,
    557, 563, 569, 571, 577, 587, 593, 599, 601, 607, 613, 617, 619, 631, 641, 643, 647, 653, 659,
    661, 673, 677, 683, 691, 701, 709, 719, 727, 733, 739, 743, 751, 757, 761, 769, 773, 787, 797,
    809, 811, 821, 823, 827, 829, 839, 853, 857, 859, 863, 877, 881, 883, 887, 907, 911, 919, 929,
    937, 941, 947, 953, 967, 971, 977, 983, 991, 997, 1009, 1013, 1019, 1021, 1031, 1033, 1039,
    1049, 1051, 1061, 1063, 1069, 1087, 1091, 1093, 1097, 1103, 1109, 1117, 1123, 1129, 1151, 1153,
    1163, 1171, 1181, 1187, 1193, 1201, 1213, 1217, 1223, 1229, 1231, 1237, 1249, 1259, 1277, 1279,
    1283, 1289, 1291, 1297, 1301, 1303, 1307, 1319, 1321, 1327, 1361, 1367, 1373, 1381, 1399, 1409,
    1423, 1427, 1429, 1433, 1439, 1447, 1451, 1453, 1459, 1471, 1481, 1483, 1487, 1489, 1493, 1499,
    1511, 1523, 1531, 1543, 1549, 1553, 1559, 1567, 1571, 1579, 1583, 1597, 1601, 1607, 1609, 1613,
    1619, 1621, 1627, 1637, 1657, 1663, 1667, 1669, 1693, 1697, 1699, 1709, 1721, 1723, 1733, 1741,
    1747, 1753, 1759, 1777, 1783, 1787, 1789, 1801, 1811, 1823, 1831, 1847, 1861, 1867, 1871, 1873,
    1877, 1879, 1889, 1901, 1907, 1913, 1931, 1933, 1949, 1951, 1973, 1979, 1987, 1993, 1997, 1999,
    2003, 2011, 2017, 2027, 2029, 2039, 2053, 2063, 2069, 2081, 2083, 2087, 2089, 2099, 2111, 2113,
    2129, 2131, 2137, 2141, 2143, 2153, 2161, 2179, 2203, 2207, 2213, 2221, 2237, 2239, 2243, 2251,
    2267, 2269, 2273, 2281, 2287, 2293, 2297, 2309, 2311, 2333, 2339, 2341, 2347, 2351, 2357, 2371,
    2377, 2381, 2383, 2389, 2393, 2399, 2411, 2417, 2423, 2437, 2441, 2447, 2459, 2467, 2473, 2477,
    2503, 2521, 2531, 2539, 2543, 2549, 2551, 2557, 2579, 2591, 2593, 2609, 2617, 2621, 2633, 2647,
    2657, 2659, 2663, 2671, 2677, 2683, 2687, 2689, 2693, 2699, 2707, 2711, 2713, 2719, 2729, 2731,
    2741, 2749, 2753, 2767, 2777, 2789, 2791, 2797, 2801, 2803, 2819, 2833, 2837, 2843, 2851, 2857,
    2861, 2879, 2887, 2897, 2903, 2909, 2917, 2927, 2939, 2953, 2957, 2963, 2969, 2971, 2999, 3001,
    3011, 3019, 3023, 3037, 3041, 3049, 3061, 3067, 3079, 3083, 3089, 3109, 3119, 3121, 3137, 3163,
    3167, 3169, 3181, 3187, 3191, 3203, 3209, 3217, 3221, 3229, 3251, 3253, 3257, 3259, 3271, 3299,
    3301, 3307, 3313, 3319, 3323, 3329, 3331, 3343, 3347, 3359, 3361, 3371, 3373, 3389, 3391, 3407,
    3413, 3433, 3449, 3457, 3461, 3463, 3467, 3469, 3491, 3499, 3511, 3517, 3527, 3529, 3533, 3539,
    3541, 3547, 3557, 3559, 3571, 3581, 3583, 3593, 3607, 3613, 3617, 3623, 3631, 3637, 3643, 3659,
    3671, 3673, 3677, 3691, 3697, 3701, 3709, 3719, 3727, 3733, 3739, 3761, 3767, 3769, 3779, 3793,
    3797, 3803, 3821, 3823, 3833, 3847, 3851, 3853, 3863, 3877, 3881, 3889, 3907, 3911, 3917, 3919,
    3923, 3929, 3931, 3943, 3947, 3967, 3989, 4001, 4003, 4007, 4013, 4019, 4021, 4027, 4049, 4051,
    4057, 4073, 4079, 4091, 4093, 4099, 4111, 4127, 4129, 4133, 4139, 4153, 4157, 4159, 4177, 4201,
    4211, 4217, 4219, 4229, 4231, 4241, 4243, 4253, 4259, 4261, 4271, 4273, 4283, 4289, 4297, 4327,
    4337, 4339, 4349, 4357, 4363, 4373, 4391, 4397, 4409, 4421, 4423, 4441, 4447, 4451, 4457, 4463,
    4481, 4483, 4493, 4507, 4513, 4517, 4519, 4523, 4547, 4549, 4561, 4567, 4583, 4591, 4597, 4603,
    4621, 4637, 4639, 4643, 4649, 4651, 4657, 4663, 4673, 4679, 4691, 4703, 4721, 4723, 4729, 4733,
    4751, 4759, 4783, 4787, 4789, 4793, 4799, 4801, 4813, 4817, 4831, 4861, 4871, 4877, 4889, 4903,
    4909, 4919, 4931, 4933, 4937, 4943, 4951, 4957, 4967, 4969, 4973, 4987, 4993, 4999, 5003, 5009,
    5011, 5021, 5023, 5039, 5051, 5059, 5077, 5081, 5087, 5099, 5101, 5107, 5113, 5119, 5147, 5153,
    5167, 5171, 5179, 5189, 5197, 5209, 5227, 5231, 5233, 5237, 5261, 5273, 5279, 5281, 5297, 5303,
    5309, 5323, 5333, 5347, 5351, 5381, 5387, 5393, 5399, 5407, 5413, 5417, 5419, 5431, 5437, 5441,
    5443, 5449, 5471, 5477, 5479, 5483, 5501, 5503, 5507, 5519, 5521, 5527, 5531, 5557, 5563, 5569,
    5573, 5581, 5591, 5623, 5639, 5641, 5647, 5651, 5653, 5657, 5659, 5669, 5683, 5689, 5693, 5701,
    5711, 5717, 5737, 5741, 5743, 5749, 5779, 5783, 5791, 5801, 5807, 5813, 5821, 5827, 5839, 5843,
    5849, 5851, 5857, 5861, 5867, 5869, 5879, 5881, 5897, 5903, 5923, 5927, 5939, 5953, 5981, 5987,
    6007, 6011, 6029, 6037, 6043, 6047, 6053, 6067, 6073, 6079, 6089, 6091, 6101, 6113, 6121, 6131,
    6133, 6143, 6151, 6163, 6173, 6197, 6199, 6203, 6211, 6217, 6221, 6229, 6247, 6257, 6263, 6269,
    6271, 6277, 6287, 6299, 6301, 6311, 6317, 6323, 6329, 6337, 6343, 6353, 6359, 6361, 6367, 6373,
    6379, 6389, 6397, 6421, 6427, 6449, 6451, 6469, 6473, 6481, 6491, 6521, 6529, 6547, 6551, 6553,
    6563, 6569, 6571, 6577, 6581, 6599, 6607, 6619, 6637, 6653, 6659, 6661, 6673, 6679, 6689, 6691,
    6701, 6703, 6709, 6719, 6733, 6737, 6761, 6763, 6779, 6781, 6791, 6793, 6803, 6823, 6827, 6829,
    6833, 6841, 6857, 6863, 6869, 6871, 6883, 6899, 6907, 6911, 6917, 6947, 6949, 6959, 6961, 6967,
    6971, 6977, 6983, 6991, 6997, 7001, 7013, 7019, 7027, 7039, 7043, 7057, 7069, 7079, 7103, 7109,
    7121, 7127, 7129, 7151, 7159, 7177, 7187, 7193, 7207, 7211, 7213, 7219, 7229, 7237, 7243, 7247,
    7253, 7283, 7297, 7307, 7309, 7321, 7331, 7333, 7349, 7351, 7369, 7393, 7411, 7417, 7433, 7451,
    7457, 7459, 7477, 7481, 7487, 7489, 7499, 7507, 7517, 7523, 7529, 7537, 7541, 7547, 7549, 7559,
    7561, 7573, 7577, 7583, 7589, 7591, 7603, 7607, 7621, 7639, 7643, 7649, 7669, 7673, 7681, 7687,
    7691, 7699, 7703, 7717, 7723, 7727, 7741, 7753, 7757, 7759, 7789, 7793, 7817, 7823, 7829, 7841,
    7853, 7867, 7873, 7877, 7879, 7883, 7901, 7907, 7919,
];
#[derive(Debug)]
struct State {
    a_a: Box<[f32]>,
    a_b: Box<[f32]>,
    a_c: Box<[f32]>,
    a_d: [f32; 52],
    a_e: Box<[f32]>,
    a_f: Box<[f32]>,
    a_g: Box<[f32]>,
    a_h: [f32; 57],
    a_i: Box<[f32]>,
    a_j: Box<[f32]>,
    a_k: Box<[f32]>,
    a_l: [f32; 54],
    a_m: Box<[f32]>,
    a_n: Box<[f32]>,
    a_o: Box<[f32]>,
    a_p: [f32; 26],
    a_q: Box<[f32]>,
    a_r: Box<[f32]>,
    a_s: Box<[f32]>,
    a_t: Box<[f32]>,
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
    c_q: i32,
    c_r: i32,
    c_s: i32,
    c_t: i32,
    o_q: f32,
    o_r: f32,
    o_s: f32,
    o_t: f32,
    f_a: f32,
    f_b: f32,
    f_c: f32,
    f_d: f32,
    fh_a: f32,
    fh_b: f32,
    fh_c: f32,
    fh_d: f32,
    fl_a: f32,
    fl_b: f32,
    fl_c: f32,
    fl_d: f32,
    h_a: f32,
    h_b: f32,
    h_c: f32,
    h_d: f32,
    h_e: f32,
    h_f: f32,
    h_g: f32,
    h_h: f32,
    h_i: f32,
    fd_la: f32,
    fd_lb: f32,
    fd_lc: f32,
    fd_ld: f32,
    fd_le: f32,
    fd_lf: f32,
    fd_lg: f32,
    fd_lh: f32,
    fd_ra: f32,
    fd_rb: f32,
    fd_rc: f32,
    fd_rd: f32,
    fd_re: f32,
    fd_rf: f32,
    fd_rg: f32,
    fd_rh: f32,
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
            a_a: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_a), 0.0, 1631),
            a_b: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_b), 0.0, 655),
            a_c: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_c), 0.0, 475),
            a_d: [0.0; 52],
            a_e: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_e), 0.0, 1154),
            a_f: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_f), 0.0, 580),
            a_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_g), 0.0, 461),
            a_h: [0.0; 57],
            a_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_i), 0.0, 1761),
            a_j: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_j), 0.0, 893),
            a_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_k), 0.0, 178),
            a_l: [0.0; 54],
            a_m: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_m), 0.0, 1803),
            a_n: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_n), 0.0, 781),
            a_o: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_o), 0.0, 157),
            a_p: [0.0; 26],
            a_q: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_q), 0.0, 1885),
            a_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_r), 0.0, 915),
            a_s: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_s), 0.0, 625),
            a_t: crate::buffer(old.map(|s| &mut s.a_t), 0.0, 7925),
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
            c_q: 1,
            c_r: 1,
            c_s: 1,
            c_t: 1,
            o_q: 0.0,
            o_r: 0.0,
            o_s: 0.0,
            o_t: 0.0,
            f_a: 0.0,
            f_b: 0.0,
            f_c: 0.0,
            f_d: 0.0,
            fh_a: 0.0,
            fh_b: 0.0,
            fh_c: 0.0,
            fh_d: 0.0,
            fl_a: 0.0,
            fl_b: 0.0,
            fl_c: 0.0,
            fl_d: 0.0,
            h_a: 0.0,
            h_b: 0.0,
            h_c: 0.0,
            h_d: 0.0,
            h_e: 0.0,
            h_f: 0.0,
            h_g: 0.0,
            h_h: 0.0,
            h_i: 0.0,
            fd_la: 0.0,
            fd_lb: 0.0,
            fd_lc: 0.0,
            fd_ld: 0.0,
            fd_le: 0.0,
            fd_lf: 0.0,
            fd_lg: 0.0,
            fd_lh: 0.0,
            fd_ra: 0.0,
            fd_rb: 0.0,
            fd_rc: 0.0,
            fd_rd: 0.0,
            fd_re: 0.0,
            fd_rf: 0.0,
            fd_rg: 0.0,
            fd_rh: 0.0,
            point_cycle: 0.0,
            point_al: 0.0,
            point_bl: 0.0,
            point_ar: 0.0,
            point_br: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<8> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_damping, control_un_solid, control_un_reflc, control_predlay, control_dry_wet, control_frnt_bk, control_bot_top, control_distnce] =
            params;
        let mut overallscale: f64 = 1.0;
        overallscale /= 48000.0;
        overallscale *= sample_rate;
        let point_derez: f32 = (f64::from(1.0f32) / overallscale) as f32;
        let bypass_pre: bool = ((control_predlay * 998.0f32) as i32) < 1;
        let mut x_: f32 = control_predlay * 998.0f32;
        let dp_t: i32 = PRIME[(x_ as i32) as usize];
        x_ = f64::sqrt(f64::from(x_ * 81.408_f32)) as f32;
        let dp_q: i32 = PRIME[(x_ as i32) as usize];
        x_ = f64::sqrt(f64::from(x_ * 81.408_f32)) as f32;
        let dp_r: i32 = PRIME[(x_ as i32) as usize];
        x_ = f64::sqrt(f64::from(x_ * 81.408_f32)) as f32;
        let dp_s: i32 = PRIME[(x_ as i32) as usize];
        let bypass_verb: bool = ((control_damping * 9.99_f32) as i32) < 1;
        let damping: f32 = 0.0625f32 - ((control_damping * 9.99_f32) as i32) as f32 * 0.003_125_f32;
        let un_solid: i32 = 4 - (control_un_solid * 4.99_f32) as i32;
        let un_reflect: i32 = 4 - (control_un_reflc * 4.99_f32) as i32;
        let wet: f32 = control_dry_wet;
        let back: f32 = control_frnt_bk;
        let ceiling: f32 = control_bot_top;
        let distance: f32 = f64::powf(
            f64::from(1.0f32 - control_distnce),
            overallscale + f64::from(1.0f32),
        ) as f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.point_cycle += point_derez;
            if self.point_cycle > 0.999_999_9_f32 {
                let dry_sample_l: f32 = input_sample_l as f32;
                let dry_sample_r: f32 = input_sample_r as f32;
                let input_sample: f32 =
                    ((input_sample_l + input_sample_r) * f64::from(0.5f32)) as f32;
                self.o_q = self.o_r
                    - self.a_q[(self.c_q + 1 - (if self.c_q + 1 > dp_q { dp_q + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_r = self.o_s
                    - self.a_r[(self.c_r + 1 - (if self.c_r + 1 > dp_r { dp_r + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_s = self.o_t
                    - self.a_s[(self.c_s + 1 - (if self.c_s + 1 > dp_s { dp_s + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_t = input_sample;
                self.a_q[self.c_q as usize] = self.o_q;
                self.a_r[self.c_r as usize] = self.o_r;
                self.a_s[self.c_s as usize] = self.o_s;
                self.a_t[self.c_t as usize] = self.o_t;
                self.c_q += 1;
                self.c_r += 1;
                self.c_s += 1;
                self.c_t += 1;
                if self.c_q > dp_q {
                    self.c_q = 0;
                }
                if self.c_r > dp_r {
                    self.c_r = 0;
                }
                if self.c_s > dp_s {
                    self.c_s = 0;
                }
                if self.c_t > dp_t {
                    self.c_t = 0;
                }
                self.o_q = self.o_q * 0.5f32 + self.a_q[self.c_q as usize];
                self.o_r = self.o_r * 0.5f32 + self.a_r[self.c_r as usize];
                self.o_s = self.o_s * 0.5f32 + self.a_s[self.c_s as usize];
                self.o_t = self.o_t * 0.0f32 + self.a_t[self.c_t as usize];
                if bypass_pre {
                    self.o_q = input_sample;
                }
                self.a_a[self.c_a as usize] = self.f_a * damping + self.o_q;
                self.a_b[self.c_b as usize] = self.f_b * damping + self.o_q;
                self.a_c[self.c_c as usize] = self.f_c * damping + self.o_q;
                self.a_d[self.c_d as usize] = self.f_d * damping + self.o_q;
                self.c_a += 1;
                self.c_b += 1;
                self.c_c += 1;
                self.c_d += 1;
                if self.c_a > D4_A {
                    self.c_a = 0;
                }
                if self.c_b > D4_B {
                    self.c_b = 0;
                }
                if self.c_c > D4_C {
                    self.c_c = 0;
                }
                if self.c_d > D4_D {
                    self.c_d = 0;
                }
                self.h_a = self.a_a[self.c_a as usize];
                self.h_b = self.a_b[self.c_b as usize];
                self.h_c = self.a_c[self.c_c as usize];
                self.h_d = self.a_d[self.c_d as usize];
                self.h_i = -(self.h_a + self.h_b + self.h_c + self.h_d);
                self.a_e[self.c_e as usize] = self.h_a * 2.0f32 + self.h_i;
                self.a_f[self.c_f as usize] = self.h_b * 2.0f32 + self.h_i;
                self.a_g[self.c_g as usize] = self.h_c * 2.0f32 + self.h_i;
                self.a_h[self.c_h as usize] = self.h_d * 2.0f32 + self.h_i;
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
                self.h_a = self.a_e[self.c_e as usize];
                self.h_b = self.a_f[self.c_f as usize];
                self.h_c = self.a_g[self.c_g as usize];
                self.h_d = self.a_h[self.c_h as usize];
                self.h_i = -(self.h_a + self.h_b + self.h_c + self.h_d);
                self.a_i[self.c_i as usize] = self.h_a * 2.0f32 + self.h_i;
                self.a_j[self.c_j as usize] = self.h_b * 2.0f32 + self.h_i;
                self.a_k[self.c_k as usize] = self.h_c * 2.0f32 + self.h_i;
                self.a_l[self.c_l as usize] = self.h_d * 2.0f32 + self.h_i;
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
                self.h_a = self.a_i[self.c_i as usize];
                self.h_b = self.a_j[self.c_j as usize];
                self.h_c = self.a_k[self.c_k as usize];
                self.h_d = self.a_l[self.c_l as usize];
                self.h_i = -(self.h_a + self.h_b + self.h_c + self.h_d);
                self.a_m[self.c_m as usize] = self.h_a * 2.0f32 + self.h_i;
                self.a_n[self.c_n as usize] = self.h_b * 2.0f32 + self.h_i;
                self.a_o[self.c_o as usize] = self.h_c * 2.0f32 + self.h_i;
                self.a_p[self.c_p as usize] = self.h_d * 2.0f32 + self.h_i;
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
                self.h_e = self.a_m[self.c_m as usize];
                self.h_f = self.a_n[self.c_n as usize];
                self.h_g = self.a_o[self.c_o as usize];
                self.h_h = self.a_p[self.c_p as usize];
                self.h_i = -(self.h_e + self.h_f + self.h_g + self.h_h);
                self.f_a = self.h_e * 2.0f32 + self.h_i;
                self.f_b = self.h_f * 2.0f32 + self.h_i;
                self.f_c = self.h_g * 2.0f32 + self.h_i;
                self.f_d = self.h_h * 2.0f32 + self.h_i;
                self.h_a *= 0.25f32;
                self.h_b *= 0.25f32;
                self.h_c *= 0.25f32;
                self.h_d *= 0.25f32;
                self.h_e *= 0.125f32;
                self.h_f *= 0.125f32;
                self.h_g *= 0.125f32;
                self.h_h *= 0.125f32;
                {
                    let selector = un_solid;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.fh_a *= 0.25f32;
                        self.f_a -= self.fh_a * 0.125f32;
                        self.fh_a += self.f_a;
                    }
                    active |= selector == 1;
                    if active {
                        self.fh_b *= 0.25f32;
                        self.f_b -= self.fh_b * 0.125f32;
                        self.fh_b += self.f_b;
                    }
                    active |= selector == 2;
                    if active {
                        self.fh_c *= 0.25f32;
                        self.f_c -= self.fh_c * 0.125f32;
                        self.fh_c += self.f_c;
                    }
                    active |= selector == 3;
                    if active {
                        self.fh_d *= 0.25f32;
                        self.f_d -= self.fh_d * 0.125f32;
                        self.fh_d += self.f_d;
                    }
                }
                {
                    let selector = un_reflect;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.f_d = (self.f_d + self.fl_d) * 0.5f32;
                        self.fl_d = self.f_d;
                    }
                    active |= selector == 1;
                    if active {
                        self.f_c = (self.f_c + self.fl_c) * 0.5f32;
                        self.fl_c = self.f_c;
                    }
                    active |= selector == 2;
                    if active {
                        self.f_b = (self.f_b + self.fl_b) * 0.5f32;
                        self.fl_b = self.f_b;
                    }
                    active |= selector == 3;
                    if active {
                        self.f_a = (self.f_a + self.fl_a) * 0.5f32;
                        self.fl_a = self.f_a;
                    }
                }

                input_sample_l = f64::from(
                    self.h_c * back * (1.0f32 - ceiling)
                        + self.h_a * (1.0f32 - ceiling) * (1.0f32 - back),
                );
                input_sample_r = f64::from(
                    self.h_d * back * (1.0f32 - ceiling)
                        + self.h_b * (1.0f32 - ceiling) * (1.0f32 - back),
                );
                input_sample_l +=
                    f64::from(self.h_g * back * ceiling + self.h_e * ceiling * (1.0f32 - back));
                input_sample_r +=
                    f64::from(self.h_h * back * ceiling + self.h_f * ceiling * (1.0f32 - back));
                if bypass_verb {
                    input_sample_l = f64::from(self.o_q);
                    input_sample_r = input_sample_l;
                }
                input_sample_l =
                    input_sample_l * f64::from(wet) + f64::from(dry_sample_l * (1.0f32 - wet));
                input_sample_r =
                    input_sample_r * f64::from(wet) + f64::from(dry_sample_r * (1.0f32 - wet));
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
            input_sample_l *= f64::from(0.5f32);
            input_sample_r *= f64::from(0.5f32);
            self.fd_le = (f64::from(distance * 0.875f32)
                * (input_sample_l - f64::from(self.fd_la) - f64::from(self.fd_le))
                + f64::from(self.fd_le)) as f32;
            self.fd_lf = distance * (self.fd_la - self.fd_lb - self.fd_lf) + self.fd_lf;
            self.fd_lg = distance * (self.fd_lb - self.fd_lc - self.fd_lg) + self.fd_lg;
            self.fd_lh = distance * (self.fd_lc - self.fd_ld - self.fd_lh) + self.fd_lh;
            self.fd_la += distance * 0.875f32 * self.fd_le;
            self.fd_lb += distance * self.fd_lf;
            self.fd_lc += distance * self.fd_lg;
            self.fd_ld += distance * self.fd_lh;
            input_sample_l = f64::from(self.fd_lc + self.fd_ld);
            self.fd_re = (f64::from(distance * 0.875f32)
                * (input_sample_r - f64::from(self.fd_ra) - f64::from(self.fd_re))
                + f64::from(self.fd_re)) as f32;
            self.fd_rf = distance * (self.fd_ra - self.fd_rb - self.fd_rf) + self.fd_rf;
            self.fd_rg = distance * (self.fd_rb - self.fd_rc - self.fd_rg) + self.fd_rg;
            self.fd_rh = distance * (self.fd_rc - self.fd_rd - self.fd_rh) + self.fd_rh;
            self.fd_ra += distance * 0.875f32 * self.fd_re;
            self.fd_rb += distance * self.fd_rf;
            self.fd_rc += distance * self.fd_rg;
            self.fd_rd += distance * self.fd_rh;
            input_sample_r = f64::from(self.fd_rc + self.fd_rd);
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
