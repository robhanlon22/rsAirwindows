//! Preponderant · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients},
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
    bands: [[TransposedState; 2]; 3],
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
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bands: Default::default(),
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
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_narrow,
            control_medium,
            control_wide,
            control_resonan,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let chase: f64 = 5e-05 / overallscale;
        let exponent = 3.0 * overallscale.cbrt();
        let q = f64::from(control_resonan).powf(3.0) * 8.0 + 0.33;
        let tune = |control: f32, resonance| {
            let frequency = (f64::from(control).powf(exponent) * 0.42).max(0.0001);
            Coefficients::tune::<Bandpass>(frequency, resonance)
        };
        let tuning = [
            tune(control_narrow, q),
            tune(control_medium, q / 2.0),
            tune(control_wide, q / 4.0),
        ];
        let volume_compensation = q.sqrt();
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry = [*left_sample, *right_sample];
            let input = [input_sample_l, input_sample_r];
            let [
                [mut bass_sample_l, mut bass_sample_r],
                [mut mid_sample_l, mut mid_sample_r],
                [mut high_sample_l, mut high_sample_r],
            ] = std::array::from_fn(|band| {
                std::array::from_fn(|ch| {
                    let history = &mut self.bands[band][ch];
                    let sample = history.bandpass(input[ch], tuning[band]);
                    history.bound::<64>();
                    sample
                })
            });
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
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
