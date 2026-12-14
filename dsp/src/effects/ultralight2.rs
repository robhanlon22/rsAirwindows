//! Ultralight2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ultralight2",
    "rsutl2",
    &[
        Parameter::new("Damping", 0.65).curve(|x| (x * 9.99).trunc()),
        Parameter::new("UnSolid", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("UnReflc", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predlay", 0.54).curve(|x| (x * 998.0).trunc()),
        Parameter::new("Dry/Wet", 0.5),
        Parameter::new("Distnce", 0.0),
    ],
);

const D4_A: i32 = 1317;
const D4_B: i32 = 40;
const D4_C: i32 = 71;
const D4_D: i32 = 74;
const D4_E: i32 = 2139;
const D4_F: i32 = 65;
const D4_G: i32 = 350;
const D4_H: i32 = 2025;
const D4_I: i32 = 654;
const D4_J: i32 = 686;
const D4_K: i32 = 384;
const D4_L: i32 = 257;
const D4_M: i32 = 1743;
const D4_N: i32 = 1764;
const D4_O: i32 = 217;
const D4_P: i32 = 1751;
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
    l_a: Box<[f32]>,
    l_b: [f32; 45],
    l_c: [f32; 76],
    l_d: [f32; 79],
    l_e: Box<[f32]>,
    l_f: [f32; 70],
    l_g: Box<[f32]>,
    l_h: Box<[f32]>,
    l_i: Box<[f32]>,
    l_j: Box<[f32]>,
    l_k: Box<[f32]>,
    l_l: Box<[f32]>,
    l_m: Box<[f32]>,
    l_n: Box<[f32]>,
    l_o: Box<[f32]>,
    l_p: Box<[f32]>,
    l_q: Box<[f32]>,
    l_r: Box<[f32]>,
    l_s: Box<[f32]>,
    l_t: Box<[f32]>,
    r_a: Box<[f32]>,
    r_b: [f32; 45],
    r_c: [f32; 76],
    r_d: [f32; 79],
    r_e: Box<[f32]>,
    r_f: [f32; 70],
    r_g: Box<[f32]>,
    r_h: Box<[f32]>,
    r_i: Box<[f32]>,
    r_j: Box<[f32]>,
    r_k: Box<[f32]>,
    r_l: Box<[f32]>,
    r_m: Box<[f32]>,
    r_n: Box<[f32]>,
    r_o: Box<[f32]>,
    r_p: Box<[f32]>,
    r_q: Box<[f32]>,
    r_r: Box<[f32]>,
    r_s: Box<[f32]>,
    r_t: Box<[f32]>,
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
    o_ql: f32,
    o_rl: f32,
    o_sl: f32,
    o_tl: f32,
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
    o_qr: f32,
    o_rr: f32,
    o_sr: f32,
    o_tr: f32,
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
            l_a: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_a), 0.0, 1322),
            l_b: [0.0; 45],
            l_c: [0.0; 76],
            l_d: [0.0; 79],
            l_e: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_e), 0.0, 2144),
            l_f: [0.0; 70],
            l_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_g), 0.0, 355),
            l_h: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_h), 0.0, 2030),
            l_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_i), 0.0, 659),
            l_j: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_j), 0.0, 691),
            l_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_k), 0.0, 389),
            l_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_l), 0.0, 262),
            l_m: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_m), 0.0, 1748),
            l_n: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_n), 0.0, 1769),
            l_o: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_o), 0.0, 222),
            l_p: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_p), 0.0, 1756),
            l_q: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_q), 0.0, 1885),
            l_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_r), 0.0, 915),
            l_s: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_s), 0.0, 625),
            l_t: crate::buffer(old.as_deref_mut().map(|s| &mut s.l_t), 0.0, 7925),
            r_a: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_a), 0.0, 1322),
            r_b: [0.0; 45],
            r_c: [0.0; 76],
            r_d: [0.0; 79],
            r_e: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_e), 0.0, 2144),
            r_f: [0.0; 70],
            r_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_g), 0.0, 355),
            r_h: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_h), 0.0, 2030),
            r_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_i), 0.0, 659),
            r_j: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_j), 0.0, 691),
            r_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_k), 0.0, 389),
            r_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_l), 0.0, 262),
            r_m: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_m), 0.0, 1748),
            r_n: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_n), 0.0, 1769),
            r_o: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_o), 0.0, 222),
            r_p: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_p), 0.0, 1756),
            r_q: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_q), 0.0, 1885),
            r_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_r), 0.0, 915),
            r_s: crate::buffer(old.as_deref_mut().map(|s| &mut s.r_s), 0.0, 625),
            r_t: crate::buffer(old.map(|s| &mut s.r_t), 0.0, 7925),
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
            o_ql: 0.0,
            o_rl: 0.0,
            o_sl: 0.0,
            o_tl: 0.0,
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
            o_qr: 0.0,
            o_rr: 0.0,
            o_sr: 0.0,
            o_tr: 0.0,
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

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_damping, control_un_solid, control_un_reflc, control_predlay, control_dry_wet, control_distnce] =
            params;
        let mut overallscale: f32 = 1.0f32;
        overallscale /= 48000.0f32;
        overallscale *= sample_rate as f32;
        let point_derez: f32 = 1.0f32 / overallscale;
        let bypass_pre: bool = if precision.is_single() {
            (control_predlay * 998.0) < 1.0
        } else {
            (f64::from(control_predlay) * 998.0) < 1.0
        };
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
            if self.point_cycle > 0.999_999_9_f32 {
                let dry_sample_l: f32 = input_sample_l;
                let dry_sample_r: f32 = input_sample_r;
                self.o_ql = self.o_rl
                    - self.l_q[(self.c_q + 1 - (if self.c_q + 1 > dp_q { dp_q + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_rl = self.o_sl
                    - self.l_r[(self.c_r + 1 - (if self.c_r + 1 > dp_r { dp_r + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_sl = self.o_tl
                    - self.l_s[(self.c_s + 1 - (if self.c_s + 1 > dp_s { dp_s + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_tl = input_sample_l;
                self.o_qr = self.o_rr
                    - self.r_q[(self.c_q + 1 - (if self.c_q + 1 > dp_q { dp_q + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_rr = self.o_sr
                    - self.r_r[(self.c_r + 1 - (if self.c_r + 1 > dp_r { dp_r + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_sr = self.o_tr
                    - self.r_s[(self.c_s + 1 - (if self.c_s + 1 > dp_s { dp_s + 1 } else { 0 }))
                        as usize]
                        * 0.5f32;
                self.o_tr = input_sample_r;
                self.l_q[self.c_q as usize] = self.o_ql;
                self.l_r[self.c_r as usize] = self.o_rl;
                self.l_s[self.c_s as usize] = self.o_sl;
                self.l_t[self.c_t as usize] = self.o_tl;
                self.r_q[self.c_q as usize] = self.o_qr;
                self.r_r[self.c_r as usize] = self.o_rr;
                self.r_s[self.c_s as usize] = self.o_sr;
                self.r_t[self.c_t as usize] = self.o_tr;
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
                self.o_ql = self.o_ql * 0.5f32 + self.l_q[self.c_q as usize];
                self.o_rl = self.o_rl * 0.5f32 + self.l_r[self.c_r as usize];
                self.o_sl = self.o_sl * 0.5f32 + self.l_s[self.c_s as usize];
                self.o_tl = self.o_tl * 0.0f32 + self.l_t[self.c_t as usize];
                self.o_qr = self.o_qr * 0.5f32 + self.r_q[self.c_q as usize];
                self.o_rr = self.o_rr * 0.5f32 + self.r_r[self.c_r as usize];
                self.o_sr = self.o_sr * 0.5f32 + self.r_s[self.c_s as usize];
                self.o_tr = self.o_tr * 0.0f32 + self.r_t[self.c_t as usize];
                if bypass_pre {
                    self.o_ql = input_sample_l;
                    self.o_qr = input_sample_r;
                }
                self.l_a[self.c_a as usize] = self.f_al * damping + self.o_ql;
                self.l_b[self.c_b as usize] = self.f_bl * damping + self.o_ql;
                self.l_c[self.c_c as usize] = self.f_cl * damping + self.o_ql;
                self.l_d[self.c_d as usize] = self.f_dl * damping + self.o_ql;
                self.r_a[self.c_a as usize] = self.f_ar * damping + self.o_qr;
                self.r_b[self.c_b as usize] = self.f_br * damping + self.o_qr;
                self.r_c[self.c_c as usize] = self.f_cr * damping + self.o_qr;
                self.r_d[self.c_d as usize] = self.f_dr * damping + self.o_qr;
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
                self.h_al = self.l_a[self.c_a as usize];
                self.h_bl = self.l_b[self.c_b as usize];
                self.h_cl = self.l_c[self.c_c as usize];
                self.h_dl = self.l_d[self.c_d as usize];
                self.h_ar = self.r_a[self.c_a as usize];
                self.h_br = self.r_b[self.c_b as usize];
                self.h_cr = self.r_c[self.c_c as usize];
                self.h_dr = self.r_d[self.c_d as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.l_e[self.c_e as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_f[self.c_f as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_g[self.c_g as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_h[self.c_h as usize] = self.h_dl * 2.0f32 + self.h_el;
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
                self.h_ar = self.r_e[self.c_e as usize];
                self.h_br = self.r_f[self.c_f as usize];
                self.h_cr = self.r_g[self.c_g as usize];
                self.h_dr = self.r_h[self.c_h as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.l_i[self.c_i as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_j[self.c_j as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_k[self.c_k as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_l[self.c_l as usize] = self.h_dl * 2.0f32 + self.h_el;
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
                self.h_ar = self.r_i[self.c_i as usize];
                self.h_br = self.r_j[self.c_j as usize];
                self.h_cr = self.r_k[self.c_k as usize];
                self.h_dr = self.r_l[self.c_l as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.l_m[self.c_m as usize] = self.h_al * 2.0f32 + self.h_el;
                self.l_n[self.c_n as usize] = self.h_bl * 2.0f32 + self.h_el;
                self.l_o[self.c_o as usize] = self.h_cl * 2.0f32 + self.h_el;
                self.l_p[self.c_p as usize] = self.h_dl * 2.0f32 + self.h_el;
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
                self.h_ar = self.r_m[self.c_m as usize];
                self.h_br = self.r_n[self.c_n as usize];
                self.h_cr = self.r_o[self.c_o as usize];
                self.h_dr = self.r_p[self.c_p as usize];
                self.h_el = -(self.h_al + self.h_bl + self.h_cl + self.h_dl);
                self.h_er = -(self.h_ar + self.h_br + self.h_cr + self.h_dr);
                self.f_al = self.h_al * 2.0f32 + self.h_el;
                self.f_bl = self.h_bl * 2.0f32 + self.h_el;
                self.f_cl = self.h_cl * 2.0f32 + self.h_el;
                self.f_dl = self.h_dl * 2.0f32 + self.h_el;
                self.f_ar = self.h_ar * 2.0f32 + self.h_er;
                self.f_br = self.h_br * 2.0f32 + self.h_er;
                self.f_cr = self.h_cr * 2.0f32 + self.h_er;
                self.f_dr = self.h_dr * 2.0f32 + self.h_er;
                {
                    let selector = un_solid;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.fh_al *= 0.25f32;
                        self.f_al -= self.fh_al * 0.125f32;
                        self.fh_al += self.f_al;
                        self.fh_ar *= 0.25f32;
                        self.f_ar -= self.fh_ar * 0.125f32;
                        self.fh_ar += self.f_ar;
                    }
                    active |= selector == 1;
                    if active {
                        self.fh_bl *= 0.25f32;
                        self.f_bl -= self.fh_bl * 0.125f32;
                        self.fh_bl += self.f_bl;
                        self.fh_br *= 0.25f32;
                        self.f_br -= self.fh_br * 0.125f32;
                        self.fh_br += self.f_br;
                    }
                    active |= selector == 2;
                    if active {
                        self.fh_cl *= 0.25f32;
                        self.f_cl -= self.fh_cl * 0.125f32;
                        self.fh_cl += self.f_cl;
                        self.fh_cr *= 0.25f32;
                        self.f_cr -= self.fh_cr * 0.125f32;
                        self.fh_cr += self.f_cr;
                    }
                    active |= selector == 3;
                    if active {
                        self.fh_dl *= 0.25f32;
                        self.f_dl -= self.fh_dl * 0.125f32;
                        self.fh_dl += self.f_dl;
                        self.fh_dr *= 0.25f32;
                        self.f_dr -= self.fh_dr * 0.125f32;
                        self.fh_dr += self.f_dr;
                    }
                }
                {
                    let selector = un_reflect;
                    let mut active = false;
                    active |= selector == 0;
                    if active {
                        self.f_dl = (self.f_dl + self.fl_dl) * 0.5f32;
                        self.fl_dl = self.f_dl;
                        self.f_dr = (self.f_dr + self.fl_dr) * 0.5f32;
                        self.fl_dr = self.f_dr;
                    }
                    active |= selector == 1;
                    if active {
                        self.f_cl = (self.f_cl + self.fl_cl) * 0.5f32;
                        self.fl_cl = self.f_cl;
                        self.f_cr = (self.f_cr + self.fl_cr) * 0.5f32;
                        self.fl_cr = self.f_cr;
                    }
                    active |= selector == 2;
                    if active {
                        self.f_bl = (self.f_bl + self.fl_bl) * 0.5f32;
                        self.fl_bl = self.f_bl;
                        self.f_br = (self.f_br + self.fl_br) * 0.5f32;
                        self.fl_br = self.f_br;
                    }
                    active |= selector == 3;
                    if active {
                        self.f_al = (self.f_al + self.fl_al) * 0.5f32;
                        self.fl_al = self.f_al;
                        self.f_ar = (self.f_ar + self.fl_ar) * 0.5f32;
                        self.fl_ar = self.f_ar;
                    }
                }
                input_sample_l = (self.h_al + self.h_bl + self.h_cl + self.h_dl) * 0.0625f32;
                input_sample_r = (self.h_ar + self.h_br + self.h_cr + self.h_dr) * 0.0625f32;
                if bypass_verb {
                    input_sample_l = self.o_ql;
                    input_sample_r = self.o_qr;
                }
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0f32 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0f32 - wet);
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
                        input_sample_l *= 0.5f32;
                        self.lsz = input_sample_l;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_l += self.lsy;
                        input_sample_l *= 0.5f32;
                        self.lsy = input_sample_l;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_l += self.lsx;
                        input_sample_l *= 0.5f32;
                        self.lsx = input_sample_l;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_l += self.lsw;
                        input_sample_l *= 0.5f32;
                        self.lsw = input_sample_l;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_l += self.lsv;
                        input_sample_l *= 0.5f32;
                        self.lsv = input_sample_l;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_l += self.lsu;
                        input_sample_l *= 0.5f32;
                        self.lsu = input_sample_l;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_l += self.lst;
                        input_sample_l *= 0.5f32;
                        self.lst = input_sample_l;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_l += self.lss;
                        input_sample_l *= 0.5f32;
                        self.lss = input_sample_l;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_l += self.lsr;
                        input_sample_l *= 0.5f32;
                        self.lsr = input_sample_l;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_l += self.lsq;
                        input_sample_l *= 0.5f32;
                        self.lsq = input_sample_l;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_l += self.lsp;
                        input_sample_l *= 0.5f32;
                        self.lsp = input_sample_l;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_l += self.lso;
                        input_sample_l *= 0.5f32;
                        self.lso = input_sample_l;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_l += self.lsn;
                        input_sample_l *= 0.5f32;
                        self.lsn = input_sample_l;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_l += self.lsm;
                        input_sample_l *= 0.5f32;
                        self.lsm = input_sample_l;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_l += self.lsl;
                        input_sample_l *= 0.5f32;
                        self.lsl = input_sample_l;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_l += self.lsk;
                        input_sample_l *= 0.5f32;
                        self.lsk = input_sample_l;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_l += self.lsj;
                        input_sample_l *= 0.5f32;
                        self.lsj = input_sample_l;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_l += self.lsi;
                        input_sample_l *= 0.5f32;
                        self.lsi = input_sample_l;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_l += self.lsh;
                        input_sample_l *= 0.5f32;
                        self.lsh = input_sample_l;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_l += self.lsg;
                        input_sample_l *= 0.5f32;
                        self.lsg = input_sample_l;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_l += self.lsf;
                        input_sample_l *= 0.5f32;
                        self.lsf = input_sample_l;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_l += self.lse;
                        input_sample_l *= 0.5f32;
                        self.lse = input_sample_l;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_l += self.lsd;
                        input_sample_l *= 0.5f32;
                        self.lsd = input_sample_l;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_l += self.lsc;
                        input_sample_l *= 0.5f32;
                        self.lsc = input_sample_l;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_l += self.lsb;
                        input_sample_l *= 0.5f32;
                        self.lsb = input_sample_l;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_l += self.lsa;
                        input_sample_l *= 0.5f32;
                        self.lsa = input_sample_l;
                    }
                    active |= selector == 26;
                    if active {
                        input_sample_l += self.ls_z;
                        input_sample_l *= 0.5f32;
                        self.ls_z = input_sample_l;
                    }
                    active |= selector == 27;
                    if active {
                        input_sample_l += self.ls_y;
                        input_sample_l *= 0.5f32;
                        self.ls_y = input_sample_l;
                    }
                    active |= selector == 28;
                    if active {
                        input_sample_l += self.ls_x;
                        input_sample_l *= 0.5f32;
                        self.ls_x = input_sample_l;
                    }
                    active |= selector == 29;
                    if active {
                        input_sample_l += self.ls_w;
                        input_sample_l *= 0.5f32;
                        self.ls_w = input_sample_l;
                    }
                    active |= selector == 30;
                    if active {
                        input_sample_l += self.ls_v;
                        input_sample_l *= 0.5f32;
                        self.ls_v = input_sample_l;
                    }
                    active |= selector == 31;
                    if active {
                        input_sample_l += self.ls_u;
                        input_sample_l *= 0.5f32;
                        self.ls_u = input_sample_l;
                    }
                    active |= selector == 32;
                    if active {
                        input_sample_l += self.ls_t;
                        input_sample_l *= 0.5f32;
                        self.ls_t = input_sample_l;
                    }
                    active |= selector == 33;
                    if active {
                        input_sample_l += self.ls_s;
                        input_sample_l *= 0.5f32;
                        self.ls_s = input_sample_l;
                    }
                    active |= selector == 34;
                    if active {
                        input_sample_l += self.ls_r;
                        input_sample_l *= 0.5f32;
                        self.ls_r = input_sample_l;
                    }
                    active |= selector == 35;
                    if active {
                        input_sample_l += self.ls_q;
                        input_sample_l *= 0.5f32;
                        self.ls_q = input_sample_l;
                    }
                    active |= selector == 36;
                    if active {
                        input_sample_l += self.ls_p;
                        input_sample_l *= 0.5f32;
                        self.ls_p = input_sample_l;
                    }
                    active |= selector == 37;
                    if active {
                        input_sample_l += self.ls_o;
                        input_sample_l *= 0.5f32;
                        self.ls_o = input_sample_l;
                    }
                    active |= selector == 38;
                    if active {
                        input_sample_l += self.ls_n;
                        input_sample_l *= 0.5f32;
                        self.ls_n = input_sample_l;
                    }
                    active |= selector == 39;
                    if active {
                        input_sample_l += self.ls_m;
                        input_sample_l *= 0.5f32;
                        self.ls_m = input_sample_l;
                    }
                    active |= selector == 40;
                    if active {
                        input_sample_l += self.ls_l;
                        input_sample_l *= 0.5f32;
                        self.ls_l = input_sample_l;
                    }
                    active |= selector == 41;
                    if active {
                        input_sample_l += self.ls_k;
                        input_sample_l *= 0.5f32;
                        self.ls_k = input_sample_l;
                    }
                    active |= selector == 42;
                    if active {
                        input_sample_l += self.ls_j;
                        input_sample_l *= 0.5f32;
                        self.ls_j = input_sample_l;
                    }
                    active |= selector == 43;
                    if active {
                        input_sample_l += self.ls_i;
                        input_sample_l *= 0.5f32;
                        self.ls_i = input_sample_l;
                    }
                    active |= selector == 44;
                    if active {
                        input_sample_l += self.ls_h;
                        input_sample_l *= 0.5f32;
                        self.ls_h = input_sample_l;
                    }
                    active |= selector == 45;
                    if active {
                        input_sample_l += self.ls_g;
                        input_sample_l *= 0.5f32;
                        self.ls_g = input_sample_l;
                    }
                    active |= selector == 46;
                    if active {
                        input_sample_l += self.ls_f;
                        input_sample_l *= 0.5f32;
                        self.ls_f = input_sample_l;
                    }
                    active |= selector == 47;
                    if active {
                        input_sample_l += self.ls_e;
                        input_sample_l *= 0.5f32;
                        self.ls_e = input_sample_l;
                    }
                    active |= selector == 48;
                    if active {
                        input_sample_l += self.ls_d;
                        input_sample_l *= 0.5f32;
                        self.ls_d = input_sample_l;
                    }
                    active |= selector == 49;
                    if active {
                        input_sample_l += self.ls_c;
                        input_sample_l *= 0.5f32;
                        self.ls_c = input_sample_l;
                    }
                    active |= selector == 50;
                    if active {
                        input_sample_l += self.ls_b;
                        input_sample_l *= 0.5f32;
                        self.ls_b = input_sample_l;
                    }
                    active |= selector == 51;
                    if active {
                        input_sample_l += self.ls_a;
                        input_sample_l *= 0.5f32;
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
                        input_sample_r *= 0.5f32;
                        self.rsz = input_sample_r;
                    }
                    active |= selector == 1;
                    if active {
                        input_sample_r += self.rsy;
                        input_sample_r *= 0.5f32;
                        self.rsy = input_sample_r;
                    }
                    active |= selector == 2;
                    if active {
                        input_sample_r += self.rsx;
                        input_sample_r *= 0.5f32;
                        self.rsx = input_sample_r;
                    }
                    active |= selector == 3;
                    if active {
                        input_sample_r += self.rsw;
                        input_sample_r *= 0.5f32;
                        self.rsw = input_sample_r;
                    }
                    active |= selector == 4;
                    if active {
                        input_sample_r += self.rsv;
                        input_sample_r *= 0.5f32;
                        self.rsv = input_sample_r;
                    }
                    active |= selector == 5;
                    if active {
                        input_sample_r += self.rsu;
                        input_sample_r *= 0.5f32;
                        self.rsu = input_sample_r;
                    }
                    active |= selector == 6;
                    if active {
                        input_sample_r += self.rst;
                        input_sample_r *= 0.5f32;
                        self.rst = input_sample_r;
                    }
                    active |= selector == 7;
                    if active {
                        input_sample_r += self.rss;
                        input_sample_r *= 0.5f32;
                        self.rss = input_sample_r;
                    }
                    active |= selector == 8;
                    if active {
                        input_sample_r += self.rsr;
                        input_sample_r *= 0.5f32;
                        self.rsr = input_sample_r;
                    }
                    active |= selector == 9;
                    if active {
                        input_sample_r += self.rsq;
                        input_sample_r *= 0.5f32;
                        self.rsq = input_sample_r;
                    }
                    active |= selector == 10;
                    if active {
                        input_sample_r += self.rsp;
                        input_sample_r *= 0.5f32;
                        self.rsp = input_sample_r;
                    }
                    active |= selector == 11;
                    if active {
                        input_sample_r += self.rso;
                        input_sample_r *= 0.5f32;
                        self.rso = input_sample_r;
                    }
                    active |= selector == 12;
                    if active {
                        input_sample_r += self.rsn;
                        input_sample_r *= 0.5f32;
                        self.rsn = input_sample_r;
                    }
                    active |= selector == 13;
                    if active {
                        input_sample_r += self.rsm;
                        input_sample_r *= 0.5f32;
                        self.rsm = input_sample_r;
                    }
                    active |= selector == 14;
                    if active {
                        input_sample_r += self.rsl;
                        input_sample_r *= 0.5f32;
                        self.rsl = input_sample_r;
                    }
                    active |= selector == 15;
                    if active {
                        input_sample_r += self.rsk;
                        input_sample_r *= 0.5f32;
                        self.rsk = input_sample_r;
                    }
                    active |= selector == 16;
                    if active {
                        input_sample_r += self.rsj;
                        input_sample_r *= 0.5f32;
                        self.rsj = input_sample_r;
                    }
                    active |= selector == 17;
                    if active {
                        input_sample_r += self.rsi;
                        input_sample_r *= 0.5f32;
                        self.rsi = input_sample_r;
                    }
                    active |= selector == 18;
                    if active {
                        input_sample_r += self.rsh;
                        input_sample_r *= 0.5f32;
                        self.rsh = input_sample_r;
                    }
                    active |= selector == 19;
                    if active {
                        input_sample_r += self.rsg;
                        input_sample_r *= 0.5f32;
                        self.rsg = input_sample_r;
                    }
                    active |= selector == 20;
                    if active {
                        input_sample_r += self.rsf;
                        input_sample_r *= 0.5f32;
                        self.rsf = input_sample_r;
                    }
                    active |= selector == 21;
                    if active {
                        input_sample_r += self.rse;
                        input_sample_r *= 0.5f32;
                        self.rse = input_sample_r;
                    }
                    active |= selector == 22;
                    if active {
                        input_sample_r += self.rsd;
                        input_sample_r *= 0.5f32;
                        self.rsd = input_sample_r;
                    }
                    active |= selector == 23;
                    if active {
                        input_sample_r += self.rsc;
                        input_sample_r *= 0.5f32;
                        self.rsc = input_sample_r;
                    }
                    active |= selector == 24;
                    if active {
                        input_sample_r += self.rsb;
                        input_sample_r *= 0.5f32;
                        self.rsb = input_sample_r;
                    }
                    active |= selector == 25;
                    if active {
                        input_sample_r += self.rsa;
                        input_sample_r *= 0.5f32;
                        self.rsa = input_sample_r;
                    }
                    active |= selector == 26;
                    if active {
                        input_sample_r += self.rs_z;
                        input_sample_r *= 0.5f32;
                        self.rs_z = input_sample_r;
                    }
                    active |= selector == 27;
                    if active {
                        input_sample_r += self.rs_y;
                        input_sample_r *= 0.5f32;
                        self.rs_y = input_sample_r;
                    }
                    active |= selector == 28;
                    if active {
                        input_sample_r += self.rs_x;
                        input_sample_r *= 0.5f32;
                        self.rs_x = input_sample_r;
                    }
                    active |= selector == 29;
                    if active {
                        input_sample_r += self.rs_w;
                        input_sample_r *= 0.5f32;
                        self.rs_w = input_sample_r;
                    }
                    active |= selector == 30;
                    if active {
                        input_sample_r += self.rs_v;
                        input_sample_r *= 0.5f32;
                        self.rs_v = input_sample_r;
                    }
                    active |= selector == 31;
                    if active {
                        input_sample_r += self.rs_u;
                        input_sample_r *= 0.5f32;
                        self.rs_u = input_sample_r;
                    }
                    active |= selector == 32;
                    if active {
                        input_sample_r += self.rs_t;
                        input_sample_r *= 0.5f32;
                        self.rs_t = input_sample_r;
                    }
                    active |= selector == 33;
                    if active {
                        input_sample_r += self.rs_s;
                        input_sample_r *= 0.5f32;
                        self.rs_s = input_sample_r;
                    }
                    active |= selector == 34;
                    if active {
                        input_sample_r += self.rs_r;
                        input_sample_r *= 0.5f32;
                        self.rs_r = input_sample_r;
                    }
                    active |= selector == 35;
                    if active {
                        input_sample_r += self.rs_q;
                        input_sample_r *= 0.5f32;
                        self.rs_q = input_sample_r;
                    }
                    active |= selector == 36;
                    if active {
                        input_sample_r += self.rs_p;
                        input_sample_r *= 0.5f32;
                        self.rs_p = input_sample_r;
                    }
                    active |= selector == 37;
                    if active {
                        input_sample_r += self.rs_o;
                        input_sample_r *= 0.5f32;
                        self.rs_o = input_sample_r;
                    }
                    active |= selector == 38;
                    if active {
                        input_sample_r += self.rs_n;
                        input_sample_r *= 0.5f32;
                        self.rs_n = input_sample_r;
                    }
                    active |= selector == 39;
                    if active {
                        input_sample_r += self.rs_m;
                        input_sample_r *= 0.5f32;
                        self.rs_m = input_sample_r;
                    }
                    active |= selector == 40;
                    if active {
                        input_sample_r += self.rs_l;
                        input_sample_r *= 0.5f32;
                        self.rs_l = input_sample_r;
                    }
                    active |= selector == 41;
                    if active {
                        input_sample_r += self.rs_k;
                        input_sample_r *= 0.5f32;
                        self.rs_k = input_sample_r;
                    }
                    active |= selector == 42;
                    if active {
                        input_sample_r += self.rs_j;
                        input_sample_r *= 0.5f32;
                        self.rs_j = input_sample_r;
                    }
                    active |= selector == 43;
                    if active {
                        input_sample_r += self.rs_i;
                        input_sample_r *= 0.5f32;
                        self.rs_i = input_sample_r;
                    }
                    active |= selector == 44;
                    if active {
                        input_sample_r += self.rs_h;
                        input_sample_r *= 0.5f32;
                        self.rs_h = input_sample_r;
                    }
                    active |= selector == 45;
                    if active {
                        input_sample_r += self.rs_g;
                        input_sample_r *= 0.5f32;
                        self.rs_g = input_sample_r;
                    }
                    active |= selector == 46;
                    if active {
                        input_sample_r += self.rs_f;
                        input_sample_r *= 0.5f32;
                        self.rs_f = input_sample_r;
                    }
                    active |= selector == 47;
                    if active {
                        input_sample_r += self.rs_e;
                        input_sample_r *= 0.5f32;
                        self.rs_e = input_sample_r;
                    }
                    active |= selector == 48;
                    if active {
                        input_sample_r += self.rs_d;
                        input_sample_r *= 0.5f32;
                        self.rs_d = input_sample_r;
                    }
                    active |= selector == 49;
                    if active {
                        input_sample_r += self.rs_c;
                        input_sample_r *= 0.5f32;
                        self.rs_c = input_sample_r;
                    }
                    active |= selector == 50;
                    if active {
                        input_sample_r += self.rs_b;
                        input_sample_r *= 0.5f32;
                        self.rs_b = input_sample_r;
                    }
                    active |= selector == 51;
                    if active {
                        input_sample_r += self.rs_a;
                        input_sample_r *= 0.5f32;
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
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            crate::noise::decorrelate(self.noise.left, &mut self.noise.right);
            *left_sample = f64::from(input_sample_l);
            *right_sample = f64::from(input_sample_r);
        }
    }
}
