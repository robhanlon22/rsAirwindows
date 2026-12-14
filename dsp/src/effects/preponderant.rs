//! Preponderant · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Preponderant",
    "rsprpo",
    &[
        Parameter::new("Narrow", 0.25),
        Parameter::new("Medium", 0.5),
        Parameter::new("Wide", 0.75),
        Parameter::new("Resonan", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    biquad_a: [f64; 15],
    biquad_b: [f64; 15],
    biquad_c: [f64; 15],
    bass_balance_l: f64,
    mid_balance_l: f64,
    high_balance_l: f64,
    bass_track_l: f64,
    mid_track_l: f64,
    high_track_l: f64,
    quickness_l: f64,
    bass_balance_r: f64,
    mid_balance_r: f64,
    high_balance_r: f64,
    bass_track_r: f64,
    mid_track_r: f64,
    high_track_r: f64,
    quickness_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            biquad_a: [0.0; 15],
            biquad_b: [0.0; 15],
            biquad_c: [0.0; 15],
            bass_balance_l: 1.0,
            mid_balance_l: 1.0,
            high_balance_l: 1.0,
            bass_track_l: 0.0,
            mid_track_l: 0.0,
            high_track_l: 0.0,
            quickness_l: 0.0001,
            bass_balance_r: 1.0,
            mid_balance_r: 1.0,
            high_balance_r: 1.0,
            bass_track_r: 0.0,
            mid_track_r: 0.0,
            high_track_r: 0.0,
            quickness_r: 0.0001,
            noise: crate::noise::Stereo::default(),
        }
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
        let &[control_narrow, control_medium, control_wide, control_resonan, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let chase: f64 = 5e-05 / overallscale;
        self.biquad_a[0] =
            f64::powf(f64::from(control_narrow), 3.0 * f64::cbrt(overallscale)) * 0.42;
        if self.biquad_a[0] < 0.0001 {
            self.biquad_a[0] = 0.0001;
        }
        self.biquad_b[0] =
            f64::powf(f64::from(control_medium), 3.0 * f64::cbrt(overallscale)) * 0.42;
        if self.biquad_b[0] < 0.0001 {
            self.biquad_b[0] = 0.0001;
        }
        self.biquad_c[0] = f64::powf(f64::from(control_wide), 3.0 * f64::cbrt(overallscale)) * 0.42;
        if self.biquad_c[0] < 0.0001 {
            self.biquad_c[0] = 0.0001;
        }
        self.biquad_a[1] = {
            self.biquad_b[1] = {
                self.biquad_c[1] = f64::powf(f64::from(control_resonan), 3.0) * 8.0 + 0.33;
                self.biquad_c[1]
            };
            self.biquad_b[1]
        };
        self.biquad_b[1] /= 2.0;
        self.biquad_c[1] /= 4.0;
        let volume_compensation = f64::sqrt(self.biquad_a[1]);
        let wet = f64::from(control_dry_wet);
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k / self.biquad_a[1] * norm;
        self.biquad_a[3] = 0.0;
        self.biquad_a[4] = -self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_b[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k / self.biquad_b[1] * norm;
        self.biquad_b[3] = 0.0;
        self.biquad_b[4] = -self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_c[0]);
        norm = 1.0 / (1.0 + k / self.biquad_c[1] + k * k);
        self.biquad_c[2] = k / self.biquad_c[1] * norm;
        self.biquad_c[3] = 0.0;
        self.biquad_c[4] = -self.biquad_c[2];
        self.biquad_c[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_c[6] = (1.0 - k / self.biquad_c[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = *left_sample;
            let dry_sample_r: f64 = *right_sample;
            let mut temp_sample_l: f64 = input_sample_l * self.biquad_a[2] + self.biquad_a[7];
            self.biquad_a[7] = -(temp_sample_l * self.biquad_a[5]) + self.biquad_a[8];
            self.biquad_a[8] = input_sample_l * self.biquad_a[4] - temp_sample_l * self.biquad_a[6];
            crate::biquad::bound_history::<64>(&mut self.biquad_a, 7);
            let mut bass_sample_l: f64 = temp_sample_l;
            let mut temp_sample_r: f64 = input_sample_r * self.biquad_a[2] + self.biquad_a[9];
            self.biquad_a[9] = -(temp_sample_r * self.biquad_a[5]) + self.biquad_a[10];
            self.biquad_a[10] =
                input_sample_r * self.biquad_a[4] - temp_sample_r * self.biquad_a[6];
            crate::biquad::bound_history::<64>(&mut self.biquad_a, 9);
            let mut bass_sample_r: f64 = temp_sample_r;
            temp_sample_l = input_sample_l * self.biquad_b[2] + self.biquad_b[7];
            self.biquad_b[7] = -(temp_sample_l * self.biquad_b[5]) + self.biquad_b[8];
            self.biquad_b[8] = input_sample_l * self.biquad_b[4] - temp_sample_l * self.biquad_b[6];
            crate::biquad::bound_history::<64>(&mut self.biquad_b, 7);
            let mut mid_sample_l: f64 = temp_sample_l;
            temp_sample_r = input_sample_r * self.biquad_b[2] + self.biquad_b[9];
            self.biquad_b[9] = -(temp_sample_r * self.biquad_b[5]) + self.biquad_b[10];
            self.biquad_b[10] =
                input_sample_r * self.biquad_b[4] - temp_sample_r * self.biquad_b[6];
            crate::biquad::bound_history::<64>(&mut self.biquad_b, 9);
            let mut mid_sample_r: f64 = temp_sample_r;
            temp_sample_l = input_sample_l * self.biquad_c[2] + self.biquad_c[7];
            self.biquad_c[7] = -(temp_sample_l * self.biquad_c[5]) + self.biquad_c[8];
            self.biquad_c[8] = input_sample_l * self.biquad_c[4] - temp_sample_l * self.biquad_c[6];
            crate::biquad::bound_history::<64>(&mut self.biquad_c, 7);
            let mut high_sample_l: f64 = temp_sample_l;
            temp_sample_r = input_sample_r * self.biquad_c[2] + self.biquad_c[9];
            self.biquad_c[9] = -(temp_sample_r * self.biquad_c[5]) + self.biquad_c[10];
            self.biquad_c[10] =
                input_sample_r * self.biquad_c[4] - temp_sample_r * self.biquad_c[6];
            crate::biquad::bound_history::<64>(&mut self.biquad_c, 9);
            let mut high_sample_r: f64 = temp_sample_r;
            self.bass_balance_l = self.bass_balance_l.clamp(0.00125, 1.0);
            self.bass_balance_r = self.bass_balance_r.clamp(0.00125, 1.0);
            self.mid_balance_l = self.mid_balance_l.clamp(0.00125, 1.0);
            self.mid_balance_r = self.mid_balance_r.clamp(0.00125, 1.0);
            self.high_balance_l = self.high_balance_l.clamp(0.00125, 1.0);
            self.high_balance_r = self.high_balance_r.clamp(0.00125, 1.0);
            bass_sample_l *= self.bass_balance_l;
            mid_sample_l *= self.mid_balance_l;
            high_sample_l *= self.high_balance_l;
            if self.bass_track_l < f64::abs(bass_sample_l) {
                self.bass_track_l = f64::abs(bass_sample_l);
            }
            if self.mid_track_l < f64::abs(mid_sample_l) {
                self.mid_track_l = f64::abs(mid_sample_l);
            }
            if self.high_track_l < f64::abs(high_sample_l) {
                self.high_track_l = f64::abs(high_sample_l);
            }
            if self.bass_track_l > self.quickness_l {
                self.bass_track_l -= self.quickness_l;
            }
            if self.mid_track_l > self.quickness_l {
                self.mid_track_l -= self.quickness_l;
            }
            if self.high_track_l > self.quickness_l {
                self.high_track_l -= self.quickness_l;
            }
            let mut disparity: f64 = 0.0;
            if disparity < f64::abs(self.bass_track_l - self.mid_track_l) {
                disparity = f64::abs(self.bass_track_l - self.mid_track_l);
            }
            if disparity < f64::abs(self.bass_track_l - self.high_track_l) {
                disparity = f64::abs(self.bass_track_l - self.high_track_l);
            }
            if disparity < f64::abs(self.mid_track_l - self.high_track_l) {
                disparity = f64::abs(self.mid_track_l - self.high_track_l);
            }
            self.quickness_l *= 1.0 - chase;
            self.quickness_l += (1.0 + disparity) * 0.0001 * chase;
            if self.bass_track_l > self.mid_track_l {
                self.bass_balance_l -= self.quickness_l;
                self.mid_balance_l += self.quickness_l;
            } else {
                self.bass_balance_l += self.quickness_l;
                self.mid_balance_l -= self.quickness_l;
            }
            if self.mid_track_l > self.high_track_l {
                self.mid_balance_l -= self.quickness_l;
                self.high_balance_l += self.quickness_l;
            } else {
                self.mid_balance_l += self.quickness_l;
                self.high_balance_l -= self.quickness_l;
            }
            if self.high_track_l > self.bass_track_l {
                self.high_balance_l -= self.quickness_l;
                self.bass_balance_l += self.quickness_l;
            } else {
                self.high_balance_l += self.quickness_l;
                self.bass_balance_l -= self.quickness_l;
            }
            if self.high_balance_l > 0.6180339887498949 {
                self.high_balance_l -= self.quickness_l * 0.001;
            } else {
                self.high_balance_l += self.quickness_l * 0.001;
            }
            if self.mid_balance_l > 0.6180339887498949 {
                self.mid_balance_l -= self.quickness_l * 0.001;
            } else {
                self.mid_balance_l += self.quickness_l * 0.001;
            }
            if self.bass_balance_l > 0.6180339887498949 {
                self.bass_balance_l -= self.quickness_l * 0.001;
            } else {
                self.bass_balance_l += self.quickness_l * 0.001;
            }
            bass_sample_r *= self.bass_balance_r;
            mid_sample_r *= self.mid_balance_r;
            high_sample_r *= self.high_balance_r;
            if self.bass_track_r < f64::abs(bass_sample_r) {
                self.bass_track_r = f64::abs(bass_sample_r);
            }
            if self.mid_track_r < f64::abs(mid_sample_r) {
                self.mid_track_r = f64::abs(mid_sample_r);
            }
            if self.high_track_r < f64::abs(high_sample_r) {
                self.high_track_r = f64::abs(high_sample_r);
            }
            if self.bass_track_r > self.quickness_r {
                self.bass_track_r -= self.quickness_r;
            }
            if self.mid_track_r > self.quickness_r {
                self.mid_track_r -= self.quickness_r;
            }
            if self.high_track_r > self.quickness_r {
                self.high_track_r -= self.quickness_r;
            }
            disparity = 0.0;
            if disparity < f64::abs(self.bass_track_r - self.mid_track_r) {
                disparity = f64::abs(self.bass_track_r - self.mid_track_r);
            }
            if disparity < f64::abs(self.bass_track_r - self.high_track_r) {
                disparity = f64::abs(self.bass_track_r - self.high_track_r);
            }
            if disparity < f64::abs(self.mid_track_r - self.high_track_r) {
                disparity = f64::abs(self.mid_track_r - self.high_track_r);
            }
            self.quickness_r *= 1.0 - chase;
            self.quickness_r += (1.0 + disparity) * 0.0001 * chase;
            if self.bass_track_r > self.mid_track_r {
                self.bass_balance_r -= self.quickness_r;
                self.mid_balance_r += self.quickness_r;
            } else {
                self.bass_balance_r += self.quickness_r;
                self.mid_balance_r -= self.quickness_r;
            }
            if self.mid_track_r > self.high_track_r {
                self.mid_balance_r -= self.quickness_r;
                self.high_balance_r += self.quickness_r;
            } else {
                self.mid_balance_r += self.quickness_r;
                self.high_balance_r -= self.quickness_r;
            }
            if self.high_track_r > self.bass_track_r {
                self.high_balance_r -= self.quickness_r;
                self.bass_balance_r += self.quickness_r;
            } else {
                self.high_balance_r += self.quickness_r;
                self.bass_balance_r -= self.quickness_r;
            }
            if self.high_balance_r > 0.6180339887498949 {
                self.high_balance_r -= self.quickness_r * 0.001;
            } else {
                self.high_balance_r += self.quickness_r * 0.001;
            }
            if self.mid_balance_r > 0.6180339887498949 {
                self.mid_balance_r -= self.quickness_r * 0.001;
            } else {
                self.mid_balance_r += self.quickness_r * 0.001;
            }
            if self.bass_balance_r > 0.6180339887498949 {
                self.bass_balance_r -= self.quickness_r * 0.001;
            } else {
                self.bass_balance_r += self.quickness_r * 0.001;
            }
            input_sample_l = (bass_sample_l + mid_sample_l + high_sample_l) * volume_compensation;
            input_sample_r = (bass_sample_r + mid_sample_r + high_sample_r) * volume_compensation;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
