//! Spiral2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Spiral2",
    "rsspis",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Presence", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_sample_al: f64,
    iir_sample_bl: f64,
    prev_sample_l: f64,
    noise: crate::noise::Stereo,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    prev_sample_r: f64,
    flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            prev_sample_l: 0.0,
            noise: crate::noise::Stereo::default(),
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            prev_sample_r: 0.0,
            flip: true,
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
        let &[control_input, control_highpass, control_presence, control_output, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let gain = f64::powf(f64::from(control_input) * 2.0, 2.0);
        let iir_amount = f64::powf(f64::from(control_highpass), 3.0) / overallscale;
        let presence = f64::from(control_presence);
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if gain != 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
                self.prev_sample_l *= gain;
                self.prev_sample_r *= gain;
            }
            if self.flip {
                self.iir_sample_al =
                    self.iir_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_ar =
                    self.iir_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_l -= self.iir_sample_al;
                input_sample_r -= self.iir_sample_ar;
            } else {
                self.iir_sample_bl =
                    self.iir_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_br =
                    self.iir_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                input_sample_l -= self.iir_sample_bl;
                input_sample_r -= self.iir_sample_br;
            }
            let mut presence_sample_l: f64 =
                f64::sin(input_sample_l * f64::abs(self.prev_sample_l))
                    / (if self.prev_sample_l == 0.0 {
                        1.0
                    } else {
                        f64::abs(self.prev_sample_l)
                    });
            let mut presence_sample_r: f64 =
                f64::sin(input_sample_r * f64::abs(self.prev_sample_r))
                    / (if self.prev_sample_r == 0.0 {
                        1.0
                    } else {
                        f64::abs(self.prev_sample_r)
                    });
            input_sample_l = f64::sin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                });
            input_sample_r = f64::sin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                });
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
                presence_sample_l *= output;
                presence_sample_r *= output;
            }
            if presence > 0.0 {
                input_sample_l = input_sample_l * (1.0 - presence) + presence_sample_l * presence;
                input_sample_r = input_sample_r * (1.0 - presence) + presence_sample_r * presence;
            }
            if wet < 1.0 {
                input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * wet;
                input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * wet;
            }
            self.prev_sample_l = dry_sample_l;
            self.prev_sample_r = dry_sample_r;
            self.flip = !self.flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
