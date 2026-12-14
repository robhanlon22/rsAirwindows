//! NonlinearSpace · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::new(&["16K", "32K", "44.1K", "48K", "64K", "88.2K", "96K"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "NonlinearSpace",
    "rsnspc",
    &[
        Parameter::new("SmpRate", 0.3).menu(MODES),
        Parameter::new("Livenes", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("Nonlin", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    verbout_l: f64,
    verbout_r: f64,
    iir_cc_sample_l: f64,
    iir_cc_sample_r: f64,
    iir_sample_l: f64,
    iir_sample_r: f64,
    d_mid: Box<[f64]>,
    d_side: Box<[f64]>,
    d_left: Box<[f64]>,
    d_right: Box<[f64]>,
    dpre_r: Box<[f64]>,
    dpre_l: Box<[f64]>,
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
    d_m: Box<[f64]>,
    d_n: Box<[f64]>,
    d_o: Box<[f64]>,
    d_p: Box<[f64]>,
    d_q: Box<[f64]>,
    d_r: Box<[f64]>,
    d_s: Box<[f64]>,
    d_t: Box<[f64]>,
    d_u: Box<[f64]>,
    d_v: Box<[f64]>,
    d_w: Box<[f64]>,
    d_x: Box<[f64]>,
    d_y: Box<[f64]>,
    d_z: Box<[f64]>,
    interpol_a: f64,
    pitchshift_a: f64,
    interpol_b: f64,
    pitchshift_b: f64,
    interpol_c: f64,
    pitchshift_c: f64,
    interpol_d: f64,
    pitchshift_d: f64,
    interpol_e: f64,
    pitchshift_e: f64,
    interpol_f: f64,
    pitchshift_f: f64,
    interpol_g: f64,
    pitchshift_g: f64,
    interpol_h: f64,
    pitchshift_h: f64,
    interpol_i: f64,
    pitchshift_i: f64,
    interpol_j: f64,
    pitchshift_j: f64,
    interpol_k: f64,
    pitchshift_k: f64,
    interpol_l: f64,
    pitchshift_l: f64,
    interpol_m: f64,
    pitchshift_m: f64,
    interpol_n: f64,
    pitchshift_n: f64,
    interpol_o: f64,
    pitchshift_o: f64,
    interpol_p: f64,
    pitchshift_p: f64,
    interpol_q: f64,
    pitchshift_q: f64,
    interpol_r: f64,
    pitchshift_r: f64,
    interpol_s: f64,
    pitchshift_s: f64,
    interpol_t: f64,
    pitchshift_t: f64,
    interpol_u: f64,
    pitchshift_u: f64,
    interpol_v: f64,
    pitchshift_v: f64,
    interpol_w: f64,
    pitchshift_w: f64,
    interpol_x: f64,
    pitchshift_x: f64,
    interpol_y: f64,
    pitchshift_y: f64,
    interpol_z: f64,
    pitchshift_z: f64,
    one_mid: i32,
    delay_mid: i32,
    maxdelay_mid: i32,
    one_side: i32,
    delay_side: i32,
    maxdelay_side: i32,
    one_left: i32,
    delay_left: i32,
    maxdelay_left: i32,
    one_right: i32,
    delay_right: i32,
    maxdelay_right: i32,
    onepre: i32,
    delaypre: i32,
    maxdelaypre: i32,
    one_a: i32,
    two_a: i32,
    tre_a: i32,
    delay_a: i32,
    maxdelay_a: i32,
    one_b: i32,
    two_b: i32,
    tre_b: i32,
    delay_b: i32,
    maxdelay_b: i32,
    one_c: i32,
    two_c: i32,
    tre_c: i32,
    delay_c: i32,
    maxdelay_c: i32,
    one_d: i32,
    two_d: i32,
    tre_d: i32,
    delay_d: i32,
    maxdelay_d: i32,
    one_e: i32,
    two_e: i32,
    tre_e: i32,
    delay_e: i32,
    maxdelay_e: i32,
    one_f: i32,
    two_f: i32,
    tre_f: i32,
    delay_f: i32,
    maxdelay_f: i32,
    one_g: i32,
    two_g: i32,
    tre_g: i32,
    delay_g: i32,
    maxdelay_g: i32,
    one_h: i32,
    two_h: i32,
    tre_h: i32,
    delay_h: i32,
    maxdelay_h: i32,
    one_i: i32,
    two_i: i32,
    tre_i: i32,
    delay_i: i32,
    maxdelay_i: i32,
    one_j: i32,
    two_j: i32,
    tre_j: i32,
    delay_j: i32,
    maxdelay_j: i32,
    one_k: i32,
    two_k: i32,
    tre_k: i32,
    delay_k: i32,
    maxdelay_k: i32,
    one_l: i32,
    two_l: i32,
    tre_l: i32,
    delay_l: i32,
    maxdelay_l: i32,
    one_m: i32,
    two_m: i32,
    tre_m: i32,
    delay_m: i32,
    maxdelay_m: i32,
    one_n: i32,
    two_n: i32,
    tre_n: i32,
    delay_n: i32,
    maxdelay_n: i32,
    one_o: i32,
    two_o: i32,
    tre_o: i32,
    delay_o: i32,
    maxdelay_o: i32,
    one_p: i32,
    two_p: i32,
    tre_p: i32,
    delay_p: i32,
    maxdelay_p: i32,
    one_q: i32,
    two_q: i32,
    tre_q: i32,
    delay_q: i32,
    maxdelay_q: i32,
    one_r: i32,
    two_r: i32,
    tre_r: i32,
    delay_r: i32,
    maxdelay_r: i32,
    one_s: i32,
    two_s: i32,
    tre_s: i32,
    delay_s: i32,
    maxdelay_s: i32,
    one_t: i32,
    two_t: i32,
    tre_t: i32,
    delay_t: i32,
    maxdelay_t: i32,
    one_u: i32,
    two_u: i32,
    tre_u: i32,
    delay_u: i32,
    maxdelay_u: i32,
    one_v: i32,
    two_v: i32,
    tre_v: i32,
    delay_v: i32,
    maxdelay_v: i32,
    one_w: i32,
    two_w: i32,
    tre_w: i32,
    delay_w: i32,
    maxdelay_w: i32,
    one_x: i32,
    two_x: i32,
    tre_x: i32,
    delay_x: i32,
    maxdelay_x: i32,
    one_y: i32,
    two_y: i32,
    tre_y: i32,
    delay_y: i32,
    maxdelay_y: i32,
    one_z: i32,
    two_z: i32,
    tre_z: i32,
    delay_z: i32,
    maxdelay_z: i32,
    lowpass_sample_aa: f64,
    lowpass_sample_ab: f64,
    lowpass_sample_ba: f64,
    lowpass_sample_bb: f64,
    lowpass_sample_ca: f64,
    lowpass_sample_cb: f64,
    lowpass_sample_da: f64,
    lowpass_sample_db: f64,
    lowpass_sample_e: f64,
    lowpass_sample_f: f64,
    lowpass_sample_g: f64,
    rowpass_sample_aa: f64,
    rowpass_sample_ab: f64,
    rowpass_sample_ba: f64,
    rowpass_sample_bb: f64,
    rowpass_sample_ca: f64,
    rowpass_sample_cb: f64,
    rowpass_sample_da: f64,
    rowpass_sample_db: f64,
    rowpass_sample_e: f64,
    rowpass_sample_f: f64,
    rowpass_sample_g: f64,
    flip: bool,
    nonlin: f64,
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
            verbout_l: 0.0,
            verbout_r: 0.0,
            iir_cc_sample_l: 0.0,
            iir_cc_sample_r: 0.0,
            iir_sample_l: 0.0,
            iir_sample_r: 0.0,
            d_mid: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_mid), 0.0, 2348),
            d_side: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_side), 0.0, 1334),
            d_left: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_left), 0.0, 5924),
            d_right: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_right), 0.0, 5926),
            dpre_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.dpre_r), 0.0, 7575),
            dpre_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.dpre_l), 0.0, 7575),
            d_a: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_a), 0.0, 7575),
            d_b: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_b), 0.0, 7309),
            d_c: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_c), 0.0, 7179),
            d_d: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_d), 0.0, 6909),
            d_e: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_e), 0.0, 6781),
            d_f: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_f), 0.0, 6523),
            d_g: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_g), 0.0, 5983),
            d_h: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_h), 0.0, 5565),
            d_i: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_i), 0.0, 5299),
            d_j: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_j), 0.0, 4905),
            d_k: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_k), 0.0, 4761),
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 4491),
            d_m: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_m), 0.0, 4393),
            d_n: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_n), 0.0, 4231),
            d_o: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_o), 0.0, 4155),
            d_p: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_p), 0.0, 3991),
            d_q: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_q), 0.0, 3661),
            d_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_r), 0.0, 3409),
            d_s: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_s), 0.0, 3253),
            d_t: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_t), 0.0, 3001),
            d_u: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_u), 0.0, 2919),
            d_v: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_v), 0.0, 2751),
            d_w: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_w), 0.0, 2505),
            d_x: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_x), 0.0, 2425),
            d_y: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_y), 0.0, 2148),
            d_z: crate::buffer(old.map(|s| &mut s.d_z), 0.0, 2090),
            interpol_a: 0.0,
            pitchshift_a: 0.0,
            interpol_b: 0.0,
            pitchshift_b: 0.0,
            interpol_c: 0.0,
            pitchshift_c: 0.0,
            interpol_d: 0.0,
            pitchshift_d: 0.0,
            interpol_e: 0.0,
            pitchshift_e: 0.0,
            interpol_f: 0.0,
            pitchshift_f: 0.0,
            interpol_g: 0.0,
            pitchshift_g: 0.0,
            interpol_h: 0.0,
            pitchshift_h: 0.0,
            interpol_i: 0.0,
            pitchshift_i: 0.0,
            interpol_j: 0.0,
            pitchshift_j: 0.0,
            interpol_k: 0.0,
            pitchshift_k: 0.0,
            interpol_l: 0.0,
            pitchshift_l: 0.0,
            interpol_m: 0.0,
            pitchshift_m: 0.0,
            interpol_n: 0.0,
            pitchshift_n: 0.0,
            interpol_o: 0.0,
            pitchshift_o: 0.0,
            interpol_p: 0.0,
            pitchshift_p: 0.0,
            interpol_q: 0.0,
            pitchshift_q: 0.0,
            interpol_r: 0.0,
            pitchshift_r: 0.0,
            interpol_s: 0.0,
            pitchshift_s: 0.0,
            interpol_t: 0.0,
            pitchshift_t: 0.0,
            interpol_u: 0.0,
            pitchshift_u: 0.0,
            interpol_v: 0.0,
            pitchshift_v: 0.0,
            interpol_w: 0.0,
            pitchshift_w: 0.0,
            interpol_x: 0.0,
            pitchshift_x: 0.0,
            interpol_y: 0.0,
            pitchshift_y: 0.0,
            interpol_z: 0.0,
            pitchshift_z: 0.0,
            one_mid: 1,
            delay_mid: 2346,
            maxdelay_mid: 2346,
            one_side: 1,
            delay_side: 1332,
            maxdelay_side: 1332,
            one_left: 1,
            delay_left: 5922,
            maxdelay_left: 5922,
            one_right: 1,
            delay_right: 5924,
            maxdelay_right: 5924,
            onepre: 1,
            delaypre: 7573,
            maxdelaypre: 7573,
            one_a: 1,
            two_a: 2,
            tre_a: 3,
            delay_a: 7573,
            maxdelay_a: 7573,
            one_b: 1,
            two_b: 2,
            tre_b: 3,
            delay_b: 7307,
            maxdelay_b: 7307,
            one_c: 1,
            two_c: 2,
            tre_c: 3,
            delay_c: 7177,
            maxdelay_c: 7177,
            one_d: 1,
            two_d: 2,
            tre_d: 3,
            delay_d: 6907,
            maxdelay_d: 6907,
            one_e: 1,
            two_e: 2,
            tre_e: 3,
            delay_e: 6779,
            maxdelay_e: 6779,
            one_f: 1,
            two_f: 2,
            tre_f: 3,
            delay_f: 6521,
            maxdelay_f: 6521,
            one_g: 1,
            two_g: 2,
            tre_g: 3,
            delay_g: 5981,
            maxdelay_g: 5981,
            one_h: 1,
            two_h: 2,
            tre_h: 3,
            delay_h: 5563,
            maxdelay_h: 5563,
            one_i: 1,
            two_i: 2,
            tre_i: 3,
            delay_i: 5297,
            maxdelay_i: 5297,
            one_j: 1,
            two_j: 2,
            tre_j: 3,
            delay_j: 4903,
            maxdelay_j: 4903,
            one_k: 1,
            two_k: 2,
            tre_k: 3,
            delay_k: 4759,
            maxdelay_k: 4759,
            one_l: 1,
            two_l: 2,
            tre_l: 3,
            delay_l: 4489,
            maxdelay_l: 4489,
            one_m: 1,
            two_m: 2,
            tre_m: 3,
            delay_m: 4391,
            maxdelay_m: 4391,
            one_n: 1,
            two_n: 2,
            tre_n: 3,
            delay_n: 4229,
            maxdelay_n: 4229,
            one_o: 1,
            two_o: 2,
            tre_o: 3,
            delay_o: 4153,
            maxdelay_o: 4153,
            one_p: 1,
            two_p: 2,
            tre_p: 3,
            delay_p: 3989,
            maxdelay_p: 3989,
            one_q: 1,
            two_q: 2,
            tre_q: 3,
            delay_q: 3659,
            maxdelay_q: 3659,
            one_r: 1,
            two_r: 2,
            tre_r: 3,
            delay_r: 3407,
            maxdelay_r: 3407,
            one_s: 1,
            two_s: 2,
            tre_s: 3,
            delay_s: 3251,
            maxdelay_s: 3251,
            one_t: 1,
            two_t: 2,
            tre_t: 3,
            delay_t: 2999,
            maxdelay_t: 2999,
            one_u: 1,
            two_u: 2,
            tre_u: 3,
            delay_u: 2917,
            maxdelay_u: 2917,
            one_v: 1,
            two_v: 2,
            tre_v: 3,
            delay_v: 2749,
            maxdelay_v: 2749,
            one_w: 1,
            two_w: 2,
            tre_w: 3,
            delay_w: 2503,
            maxdelay_w: 2503,
            one_x: 1,
            two_x: 2,
            tre_x: 3,
            delay_x: 2423,
            maxdelay_x: 2423,
            one_y: 1,
            two_y: 2,
            tre_y: 3,
            delay_y: 2146,
            maxdelay_y: 2146,
            one_z: 1,
            two_z: 2,
            tre_z: 3,
            delay_z: 2088,
            maxdelay_z: 2088,
            lowpass_sample_aa: 0.0,
            lowpass_sample_ab: 0.0,
            lowpass_sample_ba: 0.0,
            lowpass_sample_bb: 0.0,
            lowpass_sample_ca: 0.0,
            lowpass_sample_cb: 0.0,
            lowpass_sample_da: 0.0,
            lowpass_sample_db: 0.0,
            lowpass_sample_e: 0.0,
            lowpass_sample_f: 0.0,
            lowpass_sample_g: 0.0,
            rowpass_sample_aa: 0.0,
            rowpass_sample_ab: 0.0,
            rowpass_sample_ba: 0.0,
            rowpass_sample_bb: 0.0,
            rowpass_sample_ca: 0.0,
            rowpass_sample_cb: 0.0,
            rowpass_sample_da: 0.0,
            rowpass_sample_db: 0.0,
            rowpass_sample_e: 0.0,
            rowpass_sample_f: 0.0,
            rowpass_sample_g: 0.0,
            flip: false,
            nonlin: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        let mut count: i32;
        {
            count = 0;
            while count < 2347 {
                state.d_mid[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 1333 {
                state.d_side[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5923 {
                state.d_left[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5925 {
                state.d_right[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7574 {
                state.dpre_r[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7574 {
                state.dpre_l[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7574 {
                state.d_a[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7308 {
                state.d_b[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 7178 {
                state.d_c[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6908 {
                state.d_d[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6780 {
                state.d_e[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 6522 {
                state.d_f[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5982 {
                state.d_g[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5564 {
                state.d_h[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 5298 {
                state.d_i[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4904 {
                state.d_j[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4760 {
                state.d_k[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4490 {
                state.d_l[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4392 {
                state.d_m[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4230 {
                state.d_n[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 4154 {
                state.d_o[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 3990 {
                state.d_p[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 3660 {
                state.d_q[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 3408 {
                state.d_r[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 3252 {
                state.d_s[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 3000 {
                state.d_t[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 2918 {
                state.d_u[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 2750 {
                state.d_v[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 2504 {
                state.d_w[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 2424 {
                state.d_x[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 2147 {
                state.d_y[count as usize] = 0.0;
                count += 1;
            }
        }
        {
            count = 0;
            while count < 2089 {
                state.d_z[count as usize] = 0.0;
                count += 1;
            }
        }
        state.pitchshift_a = 1.0 / f64::from(state.maxdelay_a);
        state.pitchshift_b = 1.0 / f64::from(state.maxdelay_b);
        state.pitchshift_c = 1.0 / f64::from(state.maxdelay_c);
        state.pitchshift_d = 1.0 / f64::from(state.maxdelay_d);
        state.pitchshift_e = 1.0 / f64::from(state.maxdelay_e);
        state.pitchshift_f = 1.0 / f64::from(state.maxdelay_f);
        state.pitchshift_g = 1.0 / f64::from(state.maxdelay_g);
        state.pitchshift_h = 1.0 / f64::from(state.maxdelay_h);
        state.pitchshift_i = 1.0 / f64::from(state.maxdelay_i);
        state.pitchshift_j = 1.0 / f64::from(state.maxdelay_j);
        state.pitchshift_k = 1.0 / f64::from(state.maxdelay_k);
        state.pitchshift_l = 1.0 / f64::from(state.maxdelay_l);
        state.pitchshift_m = 1.0 / f64::from(state.maxdelay_m);
        state.pitchshift_n = 1.0 / f64::from(state.maxdelay_n);
        state.pitchshift_o = 1.0 / f64::from(state.maxdelay_o);
        state.pitchshift_p = 1.0 / f64::from(state.maxdelay_p);
        state.pitchshift_q = 1.0 / f64::from(state.maxdelay_q);
        state.pitchshift_r = 1.0 / f64::from(state.maxdelay_r);
        state.pitchshift_s = 1.0 / f64::from(state.maxdelay_s);
        state.pitchshift_t = 1.0 / f64::from(state.maxdelay_t);
        state.pitchshift_u = 1.0 / f64::from(state.maxdelay_u);
        state.pitchshift_v = 1.0 / f64::from(state.maxdelay_v);
        state.pitchshift_w = 1.0 / f64::from(state.maxdelay_w);
        state.pitchshift_x = 1.0 / f64::from(state.maxdelay_x);
        state.pitchshift_y = 1.0 / f64::from(state.maxdelay_y);
        state.pitchshift_z = 1.0 / f64::from(state.maxdelay_z);
        state.flip = true;
        state
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_smp_rate, control_livenes, control_treble, control_bass, control_nonlin, control_dry_wet] =
            params;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut mid: f64;
        let mut side: f64;
        let mut overallscale: f64 = 1.0;
        let samplerate = MODES.index(control_smp_rate) + 1;
        match samplerate {
            1 => {
                overallscale *= 16.0 / 44.1;
            }
            2 => {
                overallscale *= 32.0 / 44.1;
            }
            3 => {
                overallscale *= 1.0;
            }
            4 => {
                overallscale *= 48.0 / 44.1;
            }
            5 => {
                overallscale *= 64.0 / 44.1;
            }
            6 => {
                overallscale *= 2.0;
            }
            7 => {
                overallscale *= 96.0 / 44.1;
            }
            _ => {}
        }
        self.nonlin *= 0.001;
        let basefeedback: f64 =
            0.45 + self.nonlin * f64::powf(f64::from(control_nonlin) * 2.0 - 1.0, 3.0);
        self.nonlin = 0.0;
        let mut tankfeedback: f64 =
            basefeedback + f64::powf(f64::from(control_livenes), 2.0) * 0.05;
        tankfeedback = tankfeedback.clamp(0.4, 0.5);
        let mut iir_amount_c: f64 = 1.0 - f64::powf(1.0 - f64::from(control_treble), 2.0);
        iir_amount_c += iir_amount_c / overallscale;
        iir_amount_c /= 2.0;
        if iir_amount_c > 1.1 {
            iir_amount_c = 1.1;
        }
        let mut iir_amount: f64 =
            (1.0 - f64::powf(f64::from(control_bass), 2.0)) * 0.09 / overallscale + 0.001;
        iir_amount = iir_amount.clamp(0.001, 1.0);
        let wetness = f64::from(control_dry_wet);
        let dryness: f64 = 1.0 - wetness;
        let roomsize: f64 = overallscale * 0.203;
        let lean: f64 = 0.125;
        let invlean: f64 = 1.0 - lean;
        let pspeed: f64 = 0.145;
        let outcouple: f64 = 0.5 - tankfeedback;
        let constallpass: f64 = 0.6180339887498949;
        let mut temp: f64;
        let mut allpasstemp: i32;
        let predelay: f64 = 0.222 * overallscale;
        self.delay_a = (f64::from(self.maxdelay_a) * roomsize) as i32;
        self.delay_b = (f64::from(self.maxdelay_b) * roomsize) as i32;
        self.delay_c = (f64::from(self.maxdelay_c) * roomsize) as i32;
        self.delay_d = (f64::from(self.maxdelay_d) * roomsize) as i32;
        self.delay_e = (f64::from(self.maxdelay_e) * roomsize) as i32;
        self.delay_f = (f64::from(self.maxdelay_f) * roomsize) as i32;
        self.delay_g = (f64::from(self.maxdelay_g) * roomsize) as i32;
        self.delay_h = (f64::from(self.maxdelay_h) * roomsize) as i32;
        self.delay_i = (f64::from(self.maxdelay_i) * roomsize) as i32;
        self.delay_j = (f64::from(self.maxdelay_j) * roomsize) as i32;
        self.delay_k = (f64::from(self.maxdelay_k) * roomsize) as i32;
        self.delay_l = (f64::from(self.maxdelay_l) * roomsize) as i32;
        self.delay_m = (f64::from(self.maxdelay_m) * roomsize) as i32;
        self.delay_n = (f64::from(self.maxdelay_n) * roomsize) as i32;
        self.delay_o = (f64::from(self.maxdelay_o) * roomsize) as i32;
        self.delay_p = (f64::from(self.maxdelay_p) * roomsize) as i32;
        self.delay_q = (f64::from(self.maxdelay_q) * roomsize) as i32;
        self.delay_r = (f64::from(self.maxdelay_r) * roomsize) as i32;
        self.delay_s = (f64::from(self.maxdelay_s) * roomsize) as i32;
        self.delay_t = (f64::from(self.maxdelay_t) * roomsize) as i32;
        self.delay_u = (f64::from(self.maxdelay_u) * roomsize) as i32;
        self.delay_v = (f64::from(self.maxdelay_v) * roomsize) as i32;
        self.delay_w = (f64::from(self.maxdelay_w) * roomsize) as i32;
        self.delay_x = (f64::from(self.maxdelay_x) * roomsize) as i32;
        self.delay_y = (f64::from(self.maxdelay_y) * roomsize) as i32;
        self.delay_z = (f64::from(self.maxdelay_z) * roomsize) as i32;
        self.delay_mid = (f64::from(self.maxdelay_mid) * roomsize) as i32;
        self.delay_side = (f64::from(self.maxdelay_side) * roomsize) as i32;
        self.delay_left = (f64::from(self.maxdelay_left) * roomsize) as i32;
        self.delay_right = (f64::from(self.maxdelay_right) * roomsize) as i32;
        self.delaypre = (f64::from(self.maxdelaypre) * predelay) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            self.dpre_l[self.onepre as usize] = input_sample_l;
            self.dpre_r[self.onepre as usize] = input_sample_r;
            self.onepre -= 1;
            if self.onepre < 0 || self.onepre > self.delaypre {
                self.onepre = self.delaypre;
            }
            input_sample_l = self.dpre_l[self.onepre as usize];
            input_sample_r = self.dpre_r[self.onepre as usize];
            self.interpol_a += self.pitchshift_a * pspeed;
            self.interpol_b += self.pitchshift_b * pspeed;
            self.interpol_c += self.pitchshift_c * pspeed;
            self.interpol_d += self.pitchshift_d * pspeed;
            self.interpol_e += self.pitchshift_e * pspeed;
            self.interpol_f += self.pitchshift_f * pspeed;
            self.interpol_g += self.pitchshift_g * pspeed;
            self.interpol_h += self.pitchshift_h * pspeed;
            self.interpol_i += self.pitchshift_i * pspeed;
            self.interpol_j += self.pitchshift_j * pspeed;
            self.interpol_k += self.pitchshift_k * pspeed;
            self.interpol_l += self.pitchshift_l * pspeed;
            self.interpol_m += self.pitchshift_m * pspeed;
            self.interpol_n += self.pitchshift_n * pspeed;
            self.interpol_o += self.pitchshift_o * pspeed;
            self.interpol_p += self.pitchshift_p * pspeed;
            self.interpol_q += self.pitchshift_q * pspeed;
            self.interpol_r += self.pitchshift_r * pspeed;
            self.interpol_s += self.pitchshift_s * pspeed;
            self.interpol_t += self.pitchshift_t * pspeed;
            self.interpol_u += self.pitchshift_u * pspeed;
            self.interpol_v += self.pitchshift_v * pspeed;
            self.interpol_w += self.pitchshift_w * pspeed;
            self.interpol_x += self.pitchshift_x * pspeed;
            self.interpol_y += self.pitchshift_y * pspeed;
            self.interpol_z += self.pitchshift_z * pspeed;
            if self.interpol_a > 1.0 {
                self.pitchshift_a = -f64::abs(self.pitchshift_a);
                self.interpol_a += self.pitchshift_a * pspeed;
            }
            if self.interpol_b > 1.0 {
                self.pitchshift_b = -f64::abs(self.pitchshift_b);
                self.interpol_b += self.pitchshift_b * pspeed;
            }
            if self.interpol_c > 1.0 {
                self.pitchshift_c = -f64::abs(self.pitchshift_c);
                self.interpol_c += self.pitchshift_c * pspeed;
            }
            if self.interpol_d > 1.0 {
                self.pitchshift_d = -f64::abs(self.pitchshift_d);
                self.interpol_d += self.pitchshift_d * pspeed;
            }
            if self.interpol_e > 1.0 {
                self.pitchshift_e = -f64::abs(self.pitchshift_e);
                self.interpol_e += self.pitchshift_e * pspeed;
            }
            if self.interpol_f > 1.0 {
                self.pitchshift_f = -f64::abs(self.pitchshift_f);
                self.interpol_f += self.pitchshift_f * pspeed;
            }
            if self.interpol_g > 1.0 {
                self.pitchshift_g = -f64::abs(self.pitchshift_g);
                self.interpol_g += self.pitchshift_g * pspeed;
            }
            if self.interpol_h > 1.0 {
                self.pitchshift_h = -f64::abs(self.pitchshift_h);
                self.interpol_h += self.pitchshift_h * pspeed;
            }
            if self.interpol_i > 1.0 {
                self.pitchshift_i = -f64::abs(self.pitchshift_i);
                self.interpol_i += self.pitchshift_i * pspeed;
            }
            if self.interpol_j > 1.0 {
                self.pitchshift_j = -f64::abs(self.pitchshift_j);
                self.interpol_j += self.pitchshift_j * pspeed;
            }
            if self.interpol_k > 1.0 {
                self.pitchshift_k = -f64::abs(self.pitchshift_k);
                self.interpol_k += self.pitchshift_k * pspeed;
            }
            if self.interpol_l > 1.0 {
                self.pitchshift_l = -f64::abs(self.pitchshift_l);
                self.interpol_l += self.pitchshift_l * pspeed;
            }
            if self.interpol_m > 1.0 {
                self.pitchshift_m = -f64::abs(self.pitchshift_m);
                self.interpol_m += self.pitchshift_m * pspeed;
            }
            if self.interpol_n > 1.0 {
                self.pitchshift_n = -f64::abs(self.pitchshift_n);
                self.interpol_n += self.pitchshift_n * pspeed;
            }
            if self.interpol_o > 1.0 {
                self.pitchshift_o = -f64::abs(self.pitchshift_o);
                self.interpol_o += self.pitchshift_o * pspeed;
            }
            if self.interpol_p > 1.0 {
                self.pitchshift_p = -f64::abs(self.pitchshift_p);
                self.interpol_p += self.pitchshift_p * pspeed;
            }
            if self.interpol_q > 1.0 {
                self.pitchshift_q = -f64::abs(self.pitchshift_q);
                self.interpol_q += self.pitchshift_q * pspeed;
            }
            if self.interpol_r > 1.0 {
                self.pitchshift_r = -f64::abs(self.pitchshift_r);
                self.interpol_r += self.pitchshift_r * pspeed;
            }
            if self.interpol_s > 1.0 {
                self.pitchshift_s = -f64::abs(self.pitchshift_s);
                self.interpol_s += self.pitchshift_s * pspeed;
            }
            if self.interpol_t > 1.0 {
                self.pitchshift_t = -f64::abs(self.pitchshift_t);
                self.interpol_t += self.pitchshift_t * pspeed;
            }
            if self.interpol_u > 1.0 {
                self.pitchshift_u = -f64::abs(self.pitchshift_u);
                self.interpol_u += self.pitchshift_u * pspeed;
            }
            if self.interpol_v > 1.0 {
                self.pitchshift_v = -f64::abs(self.pitchshift_v);
                self.interpol_v += self.pitchshift_v * pspeed;
            }
            if self.interpol_w > 1.0 {
                self.pitchshift_w = -f64::abs(self.pitchshift_w);
                self.interpol_w += self.pitchshift_w * pspeed;
            }
            if self.interpol_x > 1.0 {
                self.pitchshift_x = -f64::abs(self.pitchshift_x);
                self.interpol_x += self.pitchshift_x * pspeed;
            }
            if self.interpol_y > 1.0 {
                self.pitchshift_y = -f64::abs(self.pitchshift_y);
                self.interpol_y += self.pitchshift_y * pspeed;
            }
            if self.interpol_z > 1.0 {
                self.pitchshift_z = -f64::abs(self.pitchshift_z);
                self.interpol_z += self.pitchshift_z * pspeed;
            }
            if self.interpol_a < 0.0 {
                self.pitchshift_a = f64::abs(self.pitchshift_a);
                self.interpol_a += self.pitchshift_a * pspeed;
            }
            if self.interpol_b < 0.0 {
                self.pitchshift_b = f64::abs(self.pitchshift_b);
                self.interpol_b += self.pitchshift_b * pspeed;
            }
            if self.interpol_c < 0.0 {
                self.pitchshift_c = f64::abs(self.pitchshift_c);
                self.interpol_c += self.pitchshift_c * pspeed;
            }
            if self.interpol_d < 0.0 {
                self.pitchshift_d = f64::abs(self.pitchshift_d);
                self.interpol_d += self.pitchshift_d * pspeed;
            }
            if self.interpol_e < 0.0 {
                self.pitchshift_e = f64::abs(self.pitchshift_e);
                self.interpol_e += self.pitchshift_e * pspeed;
            }
            if self.interpol_f < 0.0 {
                self.pitchshift_f = f64::abs(self.pitchshift_f);
                self.interpol_f += self.pitchshift_f * pspeed;
            }
            if self.interpol_g < 0.0 {
                self.pitchshift_g = f64::abs(self.pitchshift_g);
                self.interpol_g += self.pitchshift_g * pspeed;
            }
            if self.interpol_h < 0.0 {
                self.pitchshift_h = f64::abs(self.pitchshift_h);
                self.interpol_h += self.pitchshift_h * pspeed;
            }
            if self.interpol_i < 0.0 {
                self.pitchshift_i = f64::abs(self.pitchshift_i);
                self.interpol_i += self.pitchshift_i * pspeed;
            }
            if self.interpol_j < 0.0 {
                self.pitchshift_j = f64::abs(self.pitchshift_j);
                self.interpol_j += self.pitchshift_j * pspeed;
            }
            if self.interpol_k < 0.0 {
                self.pitchshift_k = f64::abs(self.pitchshift_k);
                self.interpol_k += self.pitchshift_k * pspeed;
            }
            if self.interpol_l < 0.0 {
                self.pitchshift_l = f64::abs(self.pitchshift_l);
                self.interpol_l += self.pitchshift_l * pspeed;
            }
            if self.interpol_m < 0.0 {
                self.pitchshift_m = f64::abs(self.pitchshift_m);
                self.interpol_m += self.pitchshift_m * pspeed;
            }
            if self.interpol_n < 0.0 {
                self.pitchshift_n = f64::abs(self.pitchshift_n);
                self.interpol_n += self.pitchshift_n * pspeed;
            }
            if self.interpol_o < 0.0 {
                self.pitchshift_o = f64::abs(self.pitchshift_o);
                self.interpol_o += self.pitchshift_o * pspeed;
            }
            if self.interpol_p < 0.0 {
                self.pitchshift_p = f64::abs(self.pitchshift_p);
                self.interpol_p += self.pitchshift_p * pspeed;
            }
            if self.interpol_q < 0.0 {
                self.pitchshift_q = f64::abs(self.pitchshift_q);
                self.interpol_q += self.pitchshift_q * pspeed;
            }
            if self.interpol_r < 0.0 {
                self.pitchshift_r = f64::abs(self.pitchshift_r);
                self.interpol_r += self.pitchshift_r * pspeed;
            }
            if self.interpol_s < 0.0 {
                self.pitchshift_s = f64::abs(self.pitchshift_s);
                self.interpol_s += self.pitchshift_s * pspeed;
            }
            if self.interpol_t < 0.0 {
                self.pitchshift_t = f64::abs(self.pitchshift_t);
                self.interpol_t += self.pitchshift_t * pspeed;
            }
            if self.interpol_u < 0.0 {
                self.pitchshift_u = f64::abs(self.pitchshift_u);
                self.interpol_u += self.pitchshift_u * pspeed;
            }
            if self.interpol_v < 0.0 {
                self.pitchshift_v = f64::abs(self.pitchshift_v);
                self.interpol_v += self.pitchshift_v * pspeed;
            }
            if self.interpol_w < 0.0 {
                self.pitchshift_w = f64::abs(self.pitchshift_w);
                self.interpol_w += self.pitchshift_w * pspeed;
            }
            if self.interpol_x < 0.0 {
                self.pitchshift_x = f64::abs(self.pitchshift_x);
                self.interpol_x += self.pitchshift_x * pspeed;
            }
            if self.interpol_y < 0.0 {
                self.pitchshift_y = f64::abs(self.pitchshift_y);
                self.interpol_y += self.pitchshift_y * pspeed;
            }
            if self.interpol_z < 0.0 {
                self.pitchshift_z = f64::abs(self.pitchshift_z);
                self.interpol_z += self.pitchshift_z * pspeed;
            }
            self.verbout_r = self.verbout_r.clamp(-1.0, 1.0);
            self.verbout_l = self.verbout_l.clamp(-1.0, 1.0);
            input_sample_l += self.verbout_r;
            input_sample_r += self.verbout_l;
            self.verbout_l = 0.0;
            self.verbout_r = 0.0;
            mid = input_sample_l + input_sample_r;
            side = input_sample_l - input_sample_r;
            allpasstemp = self.one_mid - 1;
            if allpasstemp < 0 || allpasstemp > self.delay_mid {
                allpasstemp = self.delay_mid;
            }
            mid -= self.d_mid[allpasstemp as usize] * constallpass;
            self.d_mid[self.one_mid as usize] = mid;
            mid *= constallpass;
            self.one_mid -= 1;
            if self.one_mid < 0 || self.one_mid > self.delay_mid {
                self.one_mid = self.delay_mid;
            }
            mid += self.d_mid[self.one_mid as usize];
            self.nonlin += f64::abs(self.d_mid[self.one_mid as usize]);
            allpasstemp = self.one_side - 1;
            if allpasstemp < 0 || allpasstemp > self.delay_side {
                allpasstemp = self.delay_side;
            }
            side -= self.d_side[allpasstemp as usize] * constallpass;
            self.d_side[self.one_side as usize] = side;
            side *= constallpass;
            self.one_side -= 1;
            if self.one_side < 0 || self.one_side > self.delay_side {
                self.one_side = self.delay_side;
            }
            side += self.d_side[self.one_side as usize];
            self.nonlin += f64::abs(self.d_side[self.one_side as usize]);
            allpasstemp = self.one_left - 1;
            if allpasstemp < 0 || allpasstemp > self.delay_left {
                allpasstemp = self.delay_left;
            }
            input_sample_l -= self.d_left[allpasstemp as usize] * constallpass;
            self.d_left[self.one_left as usize] = self.verbout_l;
            input_sample_l *= constallpass;
            self.one_left -= 1;
            if self.one_left < 0 || self.one_left > self.delay_left {
                self.one_left = self.delay_left;
            }
            input_sample_l += self.d_left[self.one_left as usize];
            self.nonlin += f64::abs(self.d_left[self.one_left as usize]);
            allpasstemp = self.one_right - 1;
            if allpasstemp < 0 || allpasstemp > self.delay_right {
                allpasstemp = self.delay_right;
            }
            input_sample_r -= self.d_right[allpasstemp as usize] * constallpass;
            self.d_right[self.one_right as usize] = self.verbout_r;
            input_sample_r *= constallpass;
            self.one_right -= 1;
            if self.one_right < 0 || self.one_right > self.delay_right {
                self.one_right = self.delay_right;
            }
            input_sample_r += self.d_right[self.one_right as usize];
            self.nonlin += f64::abs(self.d_right[self.one_right as usize]);
            input_sample_l += (mid + side) / 2.0;
            input_sample_r += (mid - side) / 2.0;
            temp = self.d_a[self.one_a as usize] * self.interpol_a;
            temp += self.d_a[self.tre_a as usize] * (1.0 - self.interpol_a);
            temp += self.d_a[self.two_a as usize];
            self.d_a[self.tre_a as usize] = temp * tankfeedback;
            self.d_a[self.tre_a as usize] += input_sample_l;
            self.one_a -= 1;
            if self.one_a < 0 || self.one_a > self.delay_a {
                self.one_a = self.delay_a;
            }
            self.two_a -= 1;
            if self.two_a < 0 || self.two_a > self.delay_a {
                self.two_a = self.delay_a;
            }
            self.tre_a -= 1;
            if self.tre_a < 0 || self.tre_a > self.delay_a {
                self.tre_a = self.delay_a;
            }
            temp = self.d_a[self.one_a as usize] * self.interpol_a;
            temp += self.d_a[self.tre_a as usize] * (1.0 - self.interpol_a);
            temp *= invlean + lean * f64::abs(self.d_a[self.two_a as usize]);
            self.verbout_l += temp;
            temp = self.d_c[self.one_c as usize] * self.interpol_c;
            temp += self.d_c[self.tre_c as usize] * (1.0 - self.interpol_c);
            temp += self.d_c[self.two_c as usize];
            self.d_c[self.tre_c as usize] = temp * tankfeedback;
            self.d_c[self.tre_c as usize] += input_sample_l;
            self.one_c -= 1;
            if self.one_c < 0 || self.one_c > self.delay_c {
                self.one_c = self.delay_c;
            }
            self.two_c -= 1;
            if self.two_c < 0 || self.two_c > self.delay_c {
                self.two_c = self.delay_c;
            }
            self.tre_c -= 1;
            if self.tre_c < 0 || self.tre_c > self.delay_c {
                self.tre_c = self.delay_c;
            }
            temp = self.d_c[self.one_c as usize] * self.interpol_c;
            temp += self.d_c[self.tre_c as usize] * (1.0 - self.interpol_c);
            temp *= invlean + lean * f64::abs(self.d_c[self.two_c as usize]);
            self.verbout_l += temp;
            temp = self.d_e[self.one_e as usize] * self.interpol_e;
            temp += self.d_e[self.tre_e as usize] * (1.0 - self.interpol_e);
            temp += self.d_e[self.two_e as usize];
            self.d_e[self.tre_e as usize] = temp * tankfeedback;
            self.d_e[self.tre_e as usize] += input_sample_l;
            self.one_e -= 1;
            if self.one_e < 0 || self.one_e > self.delay_e {
                self.one_e = self.delay_e;
            }
            self.two_e -= 1;
            if self.two_e < 0 || self.two_e > self.delay_e {
                self.two_e = self.delay_e;
            }
            self.tre_e -= 1;
            if self.tre_e < 0 || self.tre_e > self.delay_e {
                self.tre_e = self.delay_e;
            }
            temp = self.d_e[self.one_e as usize] * self.interpol_e;
            temp += self.d_e[self.tre_e as usize] * (1.0 - self.interpol_e);
            temp *= invlean + lean * f64::abs(self.d_e[self.two_e as usize]);
            self.verbout_l += temp;
            temp = self.d_g[self.one_g as usize] * self.interpol_g;
            temp += self.d_g[self.tre_g as usize] * (1.0 - self.interpol_g);
            temp += self.d_g[self.two_g as usize];
            self.d_g[self.tre_g as usize] = temp * tankfeedback;
            self.d_g[self.tre_g as usize] += input_sample_l;
            self.one_g -= 1;
            if self.one_g < 0 || self.one_g > self.delay_g {
                self.one_g = self.delay_g;
            }
            self.two_g -= 1;
            if self.two_g < 0 || self.two_g > self.delay_g {
                self.two_g = self.delay_g;
            }
            self.tre_g -= 1;
            if self.tre_g < 0 || self.tre_g > self.delay_g {
                self.tre_g = self.delay_g;
            }
            temp = self.d_g[self.one_g as usize] * self.interpol_g;
            temp += self.d_g[self.tre_g as usize] * (1.0 - self.interpol_g);
            temp *= invlean + lean * f64::abs(self.d_g[self.two_g as usize]);
            self.verbout_l += temp;
            temp = self.d_i[self.one_i as usize] * self.interpol_i;
            temp += self.d_i[self.tre_i as usize] * (1.0 - self.interpol_i);
            temp += self.d_i[self.two_i as usize];
            self.d_i[self.tre_i as usize] = temp * tankfeedback;
            self.d_i[self.tre_i as usize] += input_sample_l;
            self.one_i -= 1;
            if self.one_i < 0 || self.one_i > self.delay_i {
                self.one_i = self.delay_i;
            }
            self.two_i -= 1;
            if self.two_i < 0 || self.two_i > self.delay_i {
                self.two_i = self.delay_i;
            }
            self.tre_i -= 1;
            if self.tre_i < 0 || self.tre_i > self.delay_i {
                self.tre_i = self.delay_i;
            }
            temp = self.d_i[self.one_i as usize] * self.interpol_i;
            temp += self.d_i[self.tre_i as usize] * (1.0 - self.interpol_i);
            temp *= invlean + lean * f64::abs(self.d_i[self.two_i as usize]);
            self.verbout_l += temp;
            temp = self.d_k[self.one_k as usize] * self.interpol_k;
            temp += self.d_k[self.tre_k as usize] * (1.0 - self.interpol_k);
            temp += self.d_k[self.two_k as usize];
            self.d_k[self.tre_k as usize] = temp * tankfeedback;
            self.d_k[self.tre_k as usize] += input_sample_l;
            self.one_k -= 1;
            if self.one_k < 0 || self.one_k > self.delay_k {
                self.one_k = self.delay_k;
            }
            self.two_k -= 1;
            if self.two_k < 0 || self.two_k > self.delay_k {
                self.two_k = self.delay_k;
            }
            self.tre_k -= 1;
            if self.tre_k < 0 || self.tre_k > self.delay_k {
                self.tre_k = self.delay_k;
            }
            temp = self.d_k[self.one_k as usize] * self.interpol_k;
            temp += self.d_k[self.tre_k as usize] * (1.0 - self.interpol_k);
            temp *= invlean + lean * f64::abs(self.d_k[self.two_k as usize]);
            self.verbout_l += temp;
            temp = self.d_m[self.one_m as usize] * self.interpol_m;
            temp += self.d_m[self.tre_m as usize] * (1.0 - self.interpol_m);
            temp += self.d_m[self.two_m as usize];
            self.d_m[self.tre_m as usize] = temp * tankfeedback;
            self.d_m[self.tre_m as usize] += input_sample_l;
            self.one_m -= 1;
            if self.one_m < 0 || self.one_m > self.delay_m {
                self.one_m = self.delay_m;
            }
            self.two_m -= 1;
            if self.two_m < 0 || self.two_m > self.delay_m {
                self.two_m = self.delay_m;
            }
            self.tre_m -= 1;
            if self.tre_m < 0 || self.tre_m > self.delay_m {
                self.tre_m = self.delay_m;
            }
            temp = self.d_m[self.one_m as usize] * self.interpol_m;
            temp += self.d_m[self.tre_m as usize] * (1.0 - self.interpol_m);
            temp *= invlean + lean * f64::abs(self.d_m[self.two_m as usize]);
            self.verbout_l += temp;
            temp = self.d_o[self.one_o as usize] * self.interpol_o;
            temp += self.d_o[self.tre_o as usize] * (1.0 - self.interpol_o);
            temp += self.d_o[self.two_o as usize];
            self.d_o[self.tre_o as usize] = temp * tankfeedback;
            self.d_o[self.tre_o as usize] += input_sample_l;
            self.one_o -= 1;
            if self.one_o < 0 || self.one_o > self.delay_o {
                self.one_o = self.delay_o;
            }
            self.two_o -= 1;
            if self.two_o < 0 || self.two_o > self.delay_o {
                self.two_o = self.delay_o;
            }
            self.tre_o -= 1;
            if self.tre_o < 0 || self.tre_o > self.delay_o {
                self.tre_o = self.delay_o;
            }
            temp = self.d_o[self.one_o as usize] * self.interpol_o;
            temp += self.d_o[self.tre_o as usize] * (1.0 - self.interpol_o);
            temp *= invlean + lean * f64::abs(self.d_o[self.two_o as usize]);
            self.verbout_l += temp;
            temp = self.d_q[self.one_q as usize] * self.interpol_q;
            temp += self.d_q[self.tre_q as usize] * (1.0 - self.interpol_q);
            temp += self.d_q[self.two_q as usize];
            self.d_q[self.tre_q as usize] = temp * tankfeedback;
            self.d_q[self.tre_q as usize] += input_sample_l;
            self.one_q -= 1;
            if self.one_q < 0 || self.one_q > self.delay_q {
                self.one_q = self.delay_q;
            }
            self.two_q -= 1;
            if self.two_q < 0 || self.two_q > self.delay_q {
                self.two_q = self.delay_q;
            }
            self.tre_q -= 1;
            if self.tre_q < 0 || self.tre_q > self.delay_q {
                self.tre_q = self.delay_q;
            }
            temp = self.d_q[self.one_q as usize] * self.interpol_q;
            temp += self.d_q[self.tre_q as usize] * (1.0 - self.interpol_q);
            temp *= invlean + lean * f64::abs(self.d_q[self.two_q as usize]);
            self.verbout_l += temp;
            temp = self.d_s[self.one_s as usize] * self.interpol_s;
            temp += self.d_s[self.tre_s as usize] * (1.0 - self.interpol_s);
            temp += self.d_s[self.two_s as usize];
            self.d_s[self.tre_s as usize] = temp * tankfeedback;
            self.d_s[self.tre_s as usize] += input_sample_l;
            self.one_s -= 1;
            if self.one_s < 0 || self.one_s > self.delay_s {
                self.one_s = self.delay_s;
            }
            self.two_s -= 1;
            if self.two_s < 0 || self.two_s > self.delay_s {
                self.two_s = self.delay_s;
            }
            self.tre_s -= 1;
            if self.tre_s < 0 || self.tre_s > self.delay_s {
                self.tre_s = self.delay_s;
            }
            temp = self.d_s[self.one_s as usize] * self.interpol_s;
            temp += self.d_s[self.tre_s as usize] * (1.0 - self.interpol_s);
            temp *= invlean + lean * f64::abs(self.d_s[self.two_s as usize]);
            self.verbout_l += temp;
            temp = self.d_u[self.one_u as usize] * self.interpol_u;
            temp += self.d_u[self.tre_u as usize] * (1.0 - self.interpol_u);
            temp += self.d_u[self.two_u as usize];
            self.d_u[self.tre_u as usize] = temp * tankfeedback;
            self.d_u[self.tre_u as usize] += input_sample_l;
            self.one_u -= 1;
            if self.one_u < 0 || self.one_u > self.delay_u {
                self.one_u = self.delay_u;
            }
            self.two_u -= 1;
            if self.two_u < 0 || self.two_u > self.delay_u {
                self.two_u = self.delay_u;
            }
            self.tre_u -= 1;
            if self.tre_u < 0 || self.tre_u > self.delay_u {
                self.tre_u = self.delay_u;
            }
            temp = self.d_u[self.one_u as usize] * self.interpol_u;
            temp += self.d_u[self.tre_u as usize] * (1.0 - self.interpol_u);
            temp *= invlean + lean * f64::abs(self.d_u[self.two_u as usize]);
            self.verbout_l += temp;
            temp = self.d_w[self.one_w as usize] * self.interpol_w;
            temp += self.d_w[self.tre_w as usize] * (1.0 - self.interpol_w);
            temp += self.d_w[self.two_w as usize];
            self.d_w[self.tre_w as usize] = temp * tankfeedback;
            self.d_w[self.tre_w as usize] += input_sample_l;
            self.one_w -= 1;
            if self.one_w < 0 || self.one_w > self.delay_w {
                self.one_w = self.delay_w;
            }
            self.two_w -= 1;
            if self.two_w < 0 || self.two_w > self.delay_w {
                self.two_w = self.delay_w;
            }
            self.tre_w -= 1;
            if self.tre_w < 0 || self.tre_w > self.delay_w {
                self.tre_w = self.delay_w;
            }
            temp = self.d_w[self.one_w as usize] * self.interpol_w;
            temp += self.d_w[self.tre_w as usize] * (1.0 - self.interpol_w);
            temp *= invlean + lean * f64::abs(self.d_w[self.two_w as usize]);
            self.verbout_l += temp;
            temp = self.d_y[self.one_y as usize] * self.interpol_y;
            temp += self.d_y[self.tre_y as usize] * (1.0 - self.interpol_y);
            temp += self.d_y[self.two_y as usize];
            self.d_y[self.tre_y as usize] = temp * tankfeedback;
            self.d_y[self.tre_y as usize] += input_sample_l;
            self.one_y -= 1;
            if self.one_y < 0 || self.one_y > self.delay_y {
                self.one_y = self.delay_y;
            }
            self.two_y -= 1;
            if self.two_y < 0 || self.two_y > self.delay_y {
                self.two_y = self.delay_y;
            }
            self.tre_y -= 1;
            if self.tre_y < 0 || self.tre_y > self.delay_y {
                self.tre_y = self.delay_y;
            }
            temp = self.d_y[self.one_y as usize] * self.interpol_y;
            temp += self.d_y[self.tre_y as usize] * (1.0 - self.interpol_y);
            temp *= invlean + lean * f64::abs(self.d_y[self.two_y as usize]);
            self.verbout_l += temp;
            temp = self.d_b[self.one_b as usize] * self.interpol_b;
            temp += self.d_b[self.tre_b as usize] * (1.0 - self.interpol_b);
            temp += self.d_b[self.two_b as usize];
            self.d_b[self.tre_b as usize] = temp * tankfeedback;
            self.d_b[self.tre_b as usize] += input_sample_r;
            self.one_b -= 1;
            if self.one_b < 0 || self.one_b > self.delay_b {
                self.one_b = self.delay_b;
            }
            self.two_b -= 1;
            if self.two_b < 0 || self.two_b > self.delay_b {
                self.two_b = self.delay_b;
            }
            self.tre_b -= 1;
            if self.tre_b < 0 || self.tre_b > self.delay_b {
                self.tre_b = self.delay_b;
            }
            temp = self.d_b[self.one_b as usize] * self.interpol_b;
            temp += self.d_b[self.tre_b as usize] * (1.0 - self.interpol_b);
            temp *= invlean + lean * f64::abs(self.d_b[self.two_b as usize]);
            self.verbout_r += temp;
            temp = self.d_d[self.one_d as usize] * self.interpol_d;
            temp += self.d_d[self.tre_d as usize] * (1.0 - self.interpol_d);
            temp += self.d_d[self.two_d as usize];
            self.d_d[self.tre_d as usize] = temp * tankfeedback;
            self.d_d[self.tre_d as usize] += input_sample_r;
            self.one_d -= 1;
            if self.one_d < 0 || self.one_d > self.delay_d {
                self.one_d = self.delay_d;
            }
            self.two_d -= 1;
            if self.two_d < 0 || self.two_d > self.delay_d {
                self.two_d = self.delay_d;
            }
            self.tre_d -= 1;
            if self.tre_d < 0 || self.tre_d > self.delay_d {
                self.tre_d = self.delay_d;
            }
            temp = self.d_d[self.one_d as usize] * self.interpol_d;
            temp += self.d_d[self.tre_d as usize] * (1.0 - self.interpol_d);
            temp *= invlean + lean * f64::abs(self.d_d[self.two_d as usize]);
            self.verbout_r += temp;
            temp = self.d_f[self.one_f as usize] * self.interpol_f;
            temp += self.d_f[self.tre_f as usize] * (1.0 - self.interpol_f);
            temp += self.d_f[self.two_f as usize];
            self.d_f[self.tre_f as usize] = temp * tankfeedback;
            self.d_f[self.tre_f as usize] += input_sample_r;
            self.one_f -= 1;
            if self.one_f < 0 || self.one_f > self.delay_f {
                self.one_f = self.delay_f;
            }
            self.two_f -= 1;
            if self.two_f < 0 || self.two_f > self.delay_f {
                self.two_f = self.delay_f;
            }
            self.tre_f -= 1;
            if self.tre_f < 0 || self.tre_f > self.delay_f {
                self.tre_f = self.delay_f;
            }
            temp = self.d_f[self.one_f as usize] * self.interpol_f;
            temp += self.d_f[self.tre_f as usize] * (1.0 - self.interpol_f);
            temp *= invlean + lean * f64::abs(self.d_f[self.two_f as usize]);
            self.verbout_r += temp;
            temp = self.d_h[self.one_h as usize] * self.interpol_h;
            temp += self.d_h[self.tre_h as usize] * (1.0 - self.interpol_h);
            temp += self.d_h[self.two_h as usize];
            self.d_h[self.tre_h as usize] = temp * tankfeedback;
            self.d_h[self.tre_h as usize] += input_sample_r;
            self.one_h -= 1;
            if self.one_h < 0 || self.one_h > self.delay_h {
                self.one_h = self.delay_h;
            }
            self.two_h -= 1;
            if self.two_h < 0 || self.two_h > self.delay_h {
                self.two_h = self.delay_h;
            }
            self.tre_h -= 1;
            if self.tre_h < 0 || self.tre_h > self.delay_h {
                self.tre_h = self.delay_h;
            }
            temp = self.d_h[self.one_h as usize] * self.interpol_h;
            temp += self.d_h[self.tre_h as usize] * (1.0 - self.interpol_h);
            temp *= invlean + lean * f64::abs(self.d_h[self.two_h as usize]);
            self.verbout_r += temp;
            temp = self.d_j[self.one_j as usize] * self.interpol_j;
            temp += self.d_j[self.tre_j as usize] * (1.0 - self.interpol_j);
            temp += self.d_j[self.two_j as usize];
            self.d_j[self.tre_j as usize] = temp * tankfeedback;
            self.d_j[self.tre_j as usize] += input_sample_r;
            self.one_j -= 1;
            if self.one_j < 0 || self.one_j > self.delay_j {
                self.one_j = self.delay_j;
            }
            self.two_j -= 1;
            if self.two_j < 0 || self.two_j > self.delay_j {
                self.two_j = self.delay_j;
            }
            self.tre_j -= 1;
            if self.tre_j < 0 || self.tre_j > self.delay_j {
                self.tre_j = self.delay_j;
            }
            temp = self.d_j[self.one_j as usize] * self.interpol_j;
            temp += self.d_j[self.tre_j as usize] * (1.0 - self.interpol_j);
            temp *= invlean + lean * f64::abs(self.d_j[self.two_j as usize]);
            self.verbout_r += temp;
            temp = self.d_l[self.one_l as usize] * self.interpol_l;
            temp += self.d_l[self.tre_l as usize] * (1.0 - self.interpol_l);
            temp += self.d_l[self.two_l as usize];
            self.d_l[self.tre_l as usize] = temp * tankfeedback;
            self.d_l[self.tre_l as usize] += input_sample_r;
            self.one_l -= 1;
            if self.one_l < 0 || self.one_l > self.delay_l {
                self.one_l = self.delay_l;
            }
            self.two_l -= 1;
            if self.two_l < 0 || self.two_l > self.delay_l {
                self.two_l = self.delay_l;
            }
            self.tre_l -= 1;
            if self.tre_l < 0 || self.tre_l > self.delay_l {
                self.tre_l = self.delay_l;
            }
            temp = self.d_l[self.one_l as usize] * self.interpol_l;
            temp += self.d_l[self.tre_l as usize] * (1.0 - self.interpol_l);
            temp *= invlean + lean * f64::abs(self.d_l[self.two_l as usize]);
            self.verbout_r += temp;
            temp = self.d_n[self.one_n as usize] * self.interpol_n;
            temp += self.d_n[self.tre_n as usize] * (1.0 - self.interpol_n);
            temp += self.d_n[self.two_n as usize];
            self.d_n[self.tre_n as usize] = temp * tankfeedback;
            self.d_n[self.tre_n as usize] += input_sample_r;
            self.one_n -= 1;
            if self.one_n < 0 || self.one_n > self.delay_n {
                self.one_n = self.delay_n;
            }
            self.two_n -= 1;
            if self.two_n < 0 || self.two_n > self.delay_n {
                self.two_n = self.delay_n;
            }
            self.tre_n -= 1;
            if self.tre_n < 0 || self.tre_n > self.delay_n {
                self.tre_n = self.delay_n;
            }
            temp = self.d_n[self.one_n as usize] * self.interpol_n;
            temp += self.d_n[self.tre_n as usize] * (1.0 - self.interpol_n);
            temp *= invlean + lean * f64::abs(self.d_n[self.two_n as usize]);
            self.verbout_r += temp;
            temp = self.d_p[self.one_p as usize] * self.interpol_p;
            temp += self.d_p[self.tre_p as usize] * (1.0 - self.interpol_p);
            temp += self.d_p[self.two_p as usize];
            self.d_p[self.tre_p as usize] = temp * tankfeedback;
            self.d_p[self.tre_p as usize] += input_sample_r;
            self.one_p -= 1;
            if self.one_p < 0 || self.one_p > self.delay_p {
                self.one_p = self.delay_p;
            }
            self.two_p -= 1;
            if self.two_p < 0 || self.two_p > self.delay_p {
                self.two_p = self.delay_p;
            }
            self.tre_p -= 1;
            if self.tre_p < 0 || self.tre_p > self.delay_p {
                self.tre_p = self.delay_p;
            }
            temp = self.d_p[self.one_p as usize] * self.interpol_p;
            temp += self.d_p[self.tre_p as usize] * (1.0 - self.interpol_p);
            temp *= invlean + lean * f64::abs(self.d_p[self.two_p as usize]);
            self.verbout_r += temp;
            temp = self.d_r[self.one_r as usize] * self.interpol_r;
            temp += self.d_r[self.tre_r as usize] * (1.0 - self.interpol_r);
            temp += self.d_r[self.two_r as usize];
            self.d_r[self.tre_r as usize] = temp * tankfeedback;
            self.d_r[self.tre_r as usize] += input_sample_r;
            self.one_r -= 1;
            if self.one_r < 0 || self.one_r > self.delay_r {
                self.one_r = self.delay_r;
            }
            self.two_r -= 1;
            if self.two_r < 0 || self.two_r > self.delay_r {
                self.two_r = self.delay_r;
            }
            self.tre_r -= 1;
            if self.tre_r < 0 || self.tre_r > self.delay_r {
                self.tre_r = self.delay_r;
            }
            temp = self.d_r[self.one_r as usize] * self.interpol_r;
            temp += self.d_r[self.tre_r as usize] * (1.0 - self.interpol_r);
            temp *= invlean + lean * f64::abs(self.d_r[self.two_r as usize]);
            self.verbout_r += temp;
            temp = self.d_t[self.one_t as usize] * self.interpol_t;
            temp += self.d_t[self.tre_t as usize] * (1.0 - self.interpol_t);
            temp += self.d_t[self.two_t as usize];
            self.d_t[self.tre_t as usize] = temp * tankfeedback;
            self.d_t[self.tre_t as usize] += input_sample_r;
            self.one_t -= 1;
            if self.one_t < 0 || self.one_t > self.delay_t {
                self.one_t = self.delay_t;
            }
            self.two_t -= 1;
            if self.two_t < 0 || self.two_t > self.delay_t {
                self.two_t = self.delay_t;
            }
            self.tre_t -= 1;
            if self.tre_t < 0 || self.tre_t > self.delay_t {
                self.tre_t = self.delay_t;
            }
            temp = self.d_t[self.one_t as usize] * self.interpol_t;
            temp += self.d_t[self.tre_t as usize] * (1.0 - self.interpol_t);
            temp *= invlean + lean * f64::abs(self.d_t[self.two_t as usize]);
            self.verbout_r += temp;
            temp = self.d_v[self.one_v as usize] * self.interpol_v;
            temp += self.d_v[self.tre_v as usize] * (1.0 - self.interpol_v);
            temp += self.d_v[self.two_v as usize];
            self.d_v[self.tre_v as usize] = temp * tankfeedback;
            self.d_v[self.tre_v as usize] += input_sample_r;
            self.one_v -= 1;
            if self.one_v < 0 || self.one_v > self.delay_v {
                self.one_v = self.delay_v;
            }
            self.two_v -= 1;
            if self.two_v < 0 || self.two_v > self.delay_v {
                self.two_v = self.delay_v;
            }
            self.tre_v -= 1;
            if self.tre_v < 0 || self.tre_v > self.delay_v {
                self.tre_v = self.delay_v;
            }
            temp = self.d_v[self.one_v as usize] * self.interpol_v;
            temp += self.d_v[self.tre_v as usize] * (1.0 - self.interpol_v);
            temp *= invlean + lean * f64::abs(self.d_v[self.two_v as usize]);
            self.verbout_r += temp;
            temp = self.d_x[self.one_x as usize] * self.interpol_x;
            temp += self.d_x[self.tre_x as usize] * (1.0 - self.interpol_x);
            temp += self.d_x[self.two_x as usize];
            self.d_x[self.tre_x as usize] = temp * tankfeedback;
            self.d_x[self.tre_x as usize] += input_sample_r;
            self.one_x -= 1;
            if self.one_x < 0 || self.one_x > self.delay_x {
                self.one_x = self.delay_x;
            }
            self.two_x -= 1;
            if self.two_x < 0 || self.two_x > self.delay_x {
                self.two_x = self.delay_x;
            }
            self.tre_x -= 1;
            if self.tre_x < 0 || self.tre_x > self.delay_x {
                self.tre_x = self.delay_x;
            }
            temp = self.d_x[self.one_x as usize] * self.interpol_x;
            temp += self.d_x[self.tre_x as usize] * (1.0 - self.interpol_x);
            temp *= invlean + lean * f64::abs(self.d_x[self.two_x as usize]);
            self.verbout_r += temp;
            temp = self.d_z[self.one_z as usize] * self.interpol_z;
            temp += self.d_z[self.tre_z as usize] * (1.0 - self.interpol_z);
            temp += self.d_z[self.two_z as usize];
            self.d_z[self.tre_z as usize] = temp * tankfeedback;
            self.d_z[self.tre_z as usize] += input_sample_r;
            self.one_z -= 1;
            if self.one_z < 0 || self.one_z > self.delay_z {
                self.one_z = self.delay_z;
            }
            self.two_z -= 1;
            if self.two_z < 0 || self.two_z > self.delay_z {
                self.two_z = self.delay_z;
            }
            self.tre_z -= 1;
            if self.tre_z < 0 || self.tre_z > self.delay_z {
                self.tre_z = self.delay_z;
            }
            temp = self.d_z[self.one_z as usize] * self.interpol_z;
            temp += self.d_z[self.tre_z as usize] * (1.0 - self.interpol_z);
            temp *= invlean + lean * f64::abs(self.d_z[self.two_z as usize]);
            self.verbout_r += temp;
            self.verbout_l /= 8.0;
            self.verbout_r /= 8.0;
            self.iir_sample_l =
                self.iir_sample_l * (1.0 - iir_amount) + self.verbout_l * iir_amount;
            self.verbout_l -= self.iir_sample_l;
            self.iir_sample_r =
                self.iir_sample_r * (1.0 - iir_amount) + self.verbout_r * iir_amount;
            self.verbout_r -= self.iir_sample_r;
            self.verbout_l *= invlean + lean * f64::abs(self.verbout_l);
            self.verbout_r *= invlean + lean * f64::abs(self.verbout_r);
            input_sample_l = self.verbout_l;
            input_sample_r = self.verbout_r;
            if self.flip {
                self.lowpass_sample_aa =
                    self.lowpass_sample_aa * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_aa;
                self.lowpass_sample_ba =
                    self.lowpass_sample_ba * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_ba;
                self.lowpass_sample_ca =
                    self.lowpass_sample_ca * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_ca;
                self.lowpass_sample_da =
                    self.lowpass_sample_da * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_da;
                self.lowpass_sample_e =
                    self.lowpass_sample_e * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_e;
            } else {
                self.lowpass_sample_ab =
                    self.lowpass_sample_ab * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_ab;
                self.lowpass_sample_bb =
                    self.lowpass_sample_bb * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_bb;
                self.lowpass_sample_cb =
                    self.lowpass_sample_cb * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_cb;
                self.lowpass_sample_db =
                    self.lowpass_sample_db * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_db;
                self.lowpass_sample_f =
                    self.lowpass_sample_f * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
                input_sample_l = self.lowpass_sample_f;
            }
            self.lowpass_sample_g =
                self.lowpass_sample_g * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
            input_sample_l =
                self.lowpass_sample_g * (1.0 - iir_amount_c) + input_sample_l * iir_amount_c;
            if self.flip {
                self.rowpass_sample_aa =
                    self.rowpass_sample_aa * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_aa;
                self.rowpass_sample_ba =
                    self.rowpass_sample_ba * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_ba;
                self.rowpass_sample_ca =
                    self.rowpass_sample_ca * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_ca;
                self.rowpass_sample_da =
                    self.rowpass_sample_da * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_da;
                self.rowpass_sample_e =
                    self.rowpass_sample_e * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_e;
            } else {
                self.rowpass_sample_ab =
                    self.rowpass_sample_ab * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_ab;
                self.rowpass_sample_bb =
                    self.rowpass_sample_bb * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_bb;
                self.rowpass_sample_cb =
                    self.rowpass_sample_cb * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_cb;
                self.rowpass_sample_db =
                    self.rowpass_sample_db * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_db;
                self.rowpass_sample_f =
                    self.rowpass_sample_f * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
                input_sample_r = self.rowpass_sample_f;
            }
            self.rowpass_sample_g =
                self.rowpass_sample_g * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
            input_sample_r =
                self.rowpass_sample_g * (1.0 - iir_amount_c) + input_sample_r * iir_amount_c;
            self.iir_cc_sample_l =
                self.iir_cc_sample_l * (1.0 - iir_amount) + self.verbout_l * iir_amount;
            self.verbout_l -= self.iir_cc_sample_l;
            self.iir_cc_sample_r =
                self.iir_cc_sample_r * (1.0 - iir_amount) + self.verbout_r * iir_amount;
            self.verbout_r -= self.iir_cc_sample_r;
            self.verbout_l *= invlean + lean * f64::abs(self.verbout_l);
            self.verbout_r *= invlean + lean * f64::abs(self.verbout_r);
            self.verbout_l = input_sample_l * outcouple;
            self.verbout_r = input_sample_r * outcouple;
            self.nonlin += f64::abs(self.verbout_l);
            self.nonlin += f64::abs(self.verbout_r);
            dry_sample_l *= dryness;
            dry_sample_r *= dryness;
            input_sample_l *= wetness;
            input_sample_r *= wetness;
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            if precision.is_single() {
                crate::noise::dither(&mut input_sample_l, self.noise.left, 5.5e-36);
                crate::noise::dither(&mut input_sample_r, self.noise.right, 5.5e-36);
            }
            self.flip = !self.flip;
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
