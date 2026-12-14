//! BezEQ2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BezEQ2",
    "rsbzer",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("x", 0.75),
        Parameter::new("Mid", 0.5),
        Parameter::new("x", 0.25),
        Parameter::new("Bass", 0.5),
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
#[derive(Debug)]
struct State {
    bez_a: [f64; 9],
    bez_b: [f64; 9],
    a_l: Box<[f64]>,
    a_r: Box<[f64]>,
    count_a: i32,
    b_l: Box<[f64]>,
    b_r: Box<[f64]>,
    count_b: i32,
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
            bez_a: [0.0; 9],
            bez_b: [0.0; 9],
            a_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_l), 0.0, 4101),
            a_r: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_r), 0.0, 4101),
            count_a: 1,
            b_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.b_l), 0.0, 4101),
            b_r: crate::buffer(old.map(|s| &mut s.b_r), 0.0, 4101),
            count_b: 1,
            noise: crate::noise::Stereo::default(),
        };
        state.bez_a[BEZ_CYCLE] = 1.0;
        state.bez_b[BEZ_CYCLE] = 1.0;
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
        let &[control_treble, control_x, control_mid, control_x3, control_bass] = params;
        let overallscale = crate::math::scale(sample_rate);
        let treble_gain = f64::from(control_treble) * 2.0;
        let mut derez_a = f64::from(control_x) / overallscale;
        derez_a = derez_a.clamp(1e-05, 1.0);
        let mut mid_delay: i32 = (1.0 / derez_a) as i32;
        if mid_delay > 4096 {
            mid_delay = 4096;
        }
        derez_a = 1.0 / f64::from(mid_delay);
        let mut mid_trim: f64 = f64::from(mid_delay) / (f64::from(mid_delay) + 1.0);
        mid_trim = 1.0 - derez_a * mid_trim;
        mid_delay = (f64::from(mid_delay) * 0.5 * mid_trim) as i32;
        let mid_gain = f64::from(control_mid) * 2.0;
        let mut derez_b = f64::powf(f64::from(control_x3), 2.0) / overallscale;
        derez_b = derez_b.clamp(1e-05, 1.0);
        let mut bass_delay: i32 = (1.0 / derez_b) as i32;
        if bass_delay > 4096 {
            bass_delay = 4096;
        }
        derez_b = 1.0 / f64::from(bass_delay);
        let mut bass_trim: f64 = f64::from(bass_delay) / (f64::from(bass_delay) + 1.0);
        bass_trim = 1.0 - derez_b * bass_trim;
        bass_delay = (f64::from(bass_delay) * 0.5 * bass_trim) as i32;
        let bass_gain = f64::from(control_bass) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.bez_a[BEZ_CYCLE] += derez_a;
            self.bez_a[BEZ_SAMP_L] += input_sample_l * derez_a;
            self.bez_a[BEZ_SAMP_R] += input_sample_r * derez_a;
            if self.bez_a[BEZ_CYCLE] > 1.0 {
                self.bez_a[BEZ_CYCLE] = 0.0;
                self.bez_a[BEZ_CL] = self.bez_a[BEZ_BL];
                self.bez_a[BEZ_BL] = self.bez_a[BEZ_AL];
                self.bez_a[BEZ_AL] = self.bez_a[BEZ_SAMP_L];
                self.bez_a[BEZ_SAMP_L] = 0.0;
                self.bez_a[BEZ_CR] = self.bez_a[BEZ_BR];
                self.bez_a[BEZ_BR] = self.bez_a[BEZ_AR];
                self.bez_a[BEZ_AR] = self.bez_a[BEZ_SAMP_R];
                self.bez_a[BEZ_SAMP_R] = 0.0;
            }
            let mut x_: f64 = self.bez_a[BEZ_CYCLE] * mid_trim;
            let mut cbl: f64 = self.bez_a[BEZ_CL] * (1.0 - x_) + self.bez_a[BEZ_BL] * x_;
            let mut bal: f64 = self.bez_a[BEZ_BL] * (1.0 - x_) + self.bez_a[BEZ_AL] * x_;
            let mut mid_l: f64 = (self.bez_a[BEZ_BL] + cbl * (1.0 - x_) + bal * x_) * 0.25;
            let mut cbr: f64 = self.bez_a[BEZ_CR] * (1.0 - x_) + self.bez_a[BEZ_BR] * x_;
            let mut bar: f64 = self.bez_a[BEZ_BR] * (1.0 - x_) + self.bez_a[BEZ_AR] * x_;
            let mut mid_r: f64 = (self.bez_a[BEZ_BR] + cbr * (1.0 - x_) + bar * x_) * 0.25;
            self.a_l[self.count_a as usize] = input_sample_l;
            self.a_r[self.count_a as usize] = input_sample_r;
            self.count_a += 1;
            if self.count_a < 0 || self.count_a > mid_delay {
                self.count_a = 0;
            }
            input_sample_l = self.a_l[(self.count_a
                - (if self.count_a > mid_delay {
                    mid_delay + 1
                } else {
                    0
                })) as usize];
            input_sample_r = self.a_r[(self.count_a
                - (if self.count_a > mid_delay {
                    mid_delay + 1
                } else {
                    0
                })) as usize];
            let treble_l: f64 = input_sample_l - mid_l;
            let treble_r: f64 = input_sample_r - mid_r;
            self.bez_b[BEZ_CYCLE] += derez_b;
            self.bez_b[BEZ_SAMP_L] += mid_l * derez_b;
            self.bez_b[BEZ_SAMP_R] += mid_r * derez_b;
            if self.bez_b[BEZ_CYCLE] > 1.0 {
                self.bez_b[BEZ_CYCLE] = 0.0;
                self.bez_b[BEZ_CL] = self.bez_b[BEZ_BL];
                self.bez_b[BEZ_BL] = self.bez_b[BEZ_AL];
                self.bez_b[BEZ_AL] = self.bez_b[BEZ_SAMP_L];
                self.bez_b[BEZ_SAMP_L] = 0.0;
                self.bez_b[BEZ_CR] = self.bez_b[BEZ_BR];
                self.bez_b[BEZ_BR] = self.bez_b[BEZ_AR];
                self.bez_b[BEZ_AR] = self.bez_b[BEZ_SAMP_R];
                self.bez_b[BEZ_SAMP_R] = 0.0;
            }
            x_ = self.bez_b[BEZ_CYCLE] * bass_trim;
            cbl = self.bez_b[BEZ_CL] * (1.0 - x_) + self.bez_b[BEZ_BL] * x_;
            bal = self.bez_b[BEZ_BL] * (1.0 - x_) + self.bez_b[BEZ_AL] * x_;
            let bass_l: f64 = (self.bez_b[BEZ_BL] + cbl * (1.0 - x_) + bal * x_) * 0.25;
            cbr = self.bez_b[BEZ_CR] * (1.0 - x_) + self.bez_b[BEZ_BR] * x_;
            bar = self.bez_b[BEZ_BR] * (1.0 - x_) + self.bez_b[BEZ_AR] * x_;
            let bass_r: f64 = (self.bez_b[BEZ_BR] + cbr * (1.0 - x_) + bar * x_) * 0.25;
            if mid_gain > 0.0001 {
                mid_l += treble_l * (treble_gain / mid_gain);
                mid_r += treble_r * (treble_gain / mid_gain);
            }
            self.b_l[self.count_b as usize] = mid_l;
            self.b_r[self.count_b as usize] = mid_r;
            self.count_b += 1;
            if self.count_b < 0 || self.count_b > bass_delay {
                self.count_b = 0;
            }
            mid_l = self.b_l[(self.count_b
                - (if self.count_b > bass_delay {
                    bass_delay + 1
                } else {
                    0
                })) as usize];
            mid_r = self.b_r[(self.count_b
                - (if self.count_b > bass_delay {
                    bass_delay + 1
                } else {
                    0
                })) as usize];
            mid_l -= bass_l;
            mid_r -= bass_r;
            input_sample_l = bass_l * bass_gain + mid_l * mid_gain;
            input_sample_r = bass_r * bass_gain + mid_r * mid_gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
