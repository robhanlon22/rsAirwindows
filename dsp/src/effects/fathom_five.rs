//! FathomFive · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "FathomFive",
    "rsfatm",
    &[
        Parameter::new("Root Note", 1.0),
        Parameter::new("SubOctave", 0.0),
        Parameter::new("Frequency", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    was_negative_l: bool,
    sub_octave_l: bool,
    iir_sample_la: f64,
    iir_sample_lb: f64,
    iir_sample_lc: f64,
    iir_sample_ld: f64,
    was_negative_r: bool,
    sub_octave_r: bool,
    iir_sample_ra: f64,
    iir_sample_rb: f64,
    iir_sample_rc: f64,
    iir_sample_rd: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_root_note, control_sub_octave, control_frequency, control_dry_wet] = params;
        let eq: f64 = 0.01 + f64::powf(f64::from(control_frequency), 4.0) / sample_rate * 32000.0;
        let dcblock: f64 = eq / 320.0;
        let mut wet = f64::from(control_dry_wet) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        let mut bridgerectifier: f64;
        let mut temp_l: f64;
        let mut temp_r: f64;
        let basstrim: f64 = 0.01 / eq + 1.0;
        if wet > 1.0 {
            wet = 1.0;
        }
        if dry > 1.0 {
            dry = 1.0;
        }
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            if input_sample_l > 0.0 {
                if self.was_negative_l {
                    self.sub_octave_l = !self.sub_octave_l;
                }
                self.was_negative_l = false;
            } else {
                self.was_negative_l = true;
            }
            if input_sample_r > 0.0 {
                if self.was_negative_r {
                    self.sub_octave_r = !self.sub_octave_r;
                }
                self.was_negative_r = false;
            } else {
                self.was_negative_r = true;
            }
            self.iir_sample_ld = self.iir_sample_ld * (1.0 - eq) + input_sample_l * eq;
            bridgerectifier = f64::abs(self.iir_sample_ld);
            if self.sub_octave_l {
                temp_l = bridgerectifier * f64::from(control_sub_octave);
            } else {
                temp_l = -bridgerectifier * f64::from(control_sub_octave);
            }
            self.iir_sample_rd = self.iir_sample_rd * (1.0 - eq) + input_sample_r * eq;
            bridgerectifier = f64::abs(self.iir_sample_rd);
            if self.sub_octave_r {
                temp_r = bridgerectifier * f64::from(control_sub_octave);
            } else {
                temp_r = -bridgerectifier * f64::from(control_sub_octave);
            }
            temp_l += input_sample_l * f64::from(control_root_note);
            temp_r += input_sample_r * f64::from(control_root_note);
            self.iir_sample_la += temp_l * eq;
            crate::math::cubic_feedback(&mut self.iir_sample_la, eq);
            if self.iir_sample_la > 0.0 {
                self.iir_sample_la -= dcblock;
            } else {
                self.iir_sample_la += dcblock;
            }
            temp_l = self.iir_sample_la * basstrim;
            self.iir_sample_ra += temp_r * eq;
            crate::math::cubic_feedback(&mut self.iir_sample_ra, eq);
            if self.iir_sample_ra > 0.0 {
                self.iir_sample_ra -= dcblock;
            } else {
                self.iir_sample_ra += dcblock;
            }
            temp_r = self.iir_sample_ra * basstrim;
            self.iir_sample_lb = self.iir_sample_lb * (1.0 - eq) + temp_l * eq;
            temp_l = self.iir_sample_lb;
            self.iir_sample_rb = self.iir_sample_rb * (1.0 - eq) + temp_r * eq;
            temp_r = self.iir_sample_rb;
            self.iir_sample_lc = self.iir_sample_lc * (1.0 - eq) + temp_l * eq;
            temp_l = self.iir_sample_lc;
            self.iir_sample_rc = self.iir_sample_rc * (1.0 - eq) + temp_r * eq;
            temp_r = self.iir_sample_rc;
            input_sample_l = input_sample_l * dry + temp_l * wet;
            input_sample_r = input_sample_r * dry + temp_r * wet;
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
