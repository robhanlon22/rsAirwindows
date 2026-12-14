//! ButterComp2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ButterComp2",
    "rsbtcq",
    &[
        Parameter::new("Compress", 0.0),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    control_apos_l: f64,
    control_aneg_l: f64,
    control_bpos_l: f64,
    control_bneg_l: f64,
    targetpos_l: f64,
    targetneg_l: f64,
    last_output_l: f64,
    control_apos_r: f64,
    control_aneg_r: f64,
    control_bpos_r: f64,
    control_bneg_r: f64,
    targetpos_r: f64,
    targetneg_r: f64,
    last_output_r: f64,
    flip: bool,
    noise: crate::noise::Stereo,
    noisesource_l: i32,
    noisesource_r: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            control_apos_l: 1.0,
            control_aneg_l: 1.0,
            control_bpos_l: 1.0,
            control_bneg_l: 1.0,
            targetpos_l: 1.0,
            targetneg_l: 1.0,
            last_output_l: 0.0,
            control_apos_r: 1.0,
            control_aneg_r: 1.0,
            control_bpos_r: 1.0,
            control_bneg_r: 1.0,
            targetpos_r: 1.0,
            targetneg_r: 1.0,
            last_output_r: 0.0,
            flip: false,
            noise: crate::noise::Stereo::default(),
            noisesource_l: 0,
            noisesource_r: 850010,
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_compress, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let inputgain = f64::powf(10.0, f64::from(control_compress) * 14.0 / 20.0);
        let compfactor: f64 = 0.012 * (f64::from(control_compress) / 135.0);
        let output = f64::from(control_output) * 2.0;
        let wet = f64::from(control_dry_wet);
        let mut outputgain: f64 = inputgain;
        outputgain -= 1.0;
        outputgain /= 1.5;
        outputgain += 1.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            input_sample_l = crate::noise::residue(input_sample_l, &mut self.noisesource_l);
            input_sample_r = crate::noise::residue(input_sample_r, &mut self.noisesource_r);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= inputgain;
            input_sample_r *= inputgain;
            let mut divisor: f64 = compfactor / (1.0 + f64::abs(self.last_output_l));
            divisor /= overallscale;
            let mut remainder: f64 = divisor;
            divisor = 1.0 - divisor;
            let mut inputpos_l: f64 = input_sample_l + 1.0;
            if inputpos_l < 0.0 {
                inputpos_l = 0.0;
            }
            let mut outputpos_l: f64 = inputpos_l / 2.0;
            if outputpos_l > 1.0 {
                outputpos_l = 1.0;
            }
            inputpos_l *= inputpos_l;
            self.targetpos_l *= divisor;
            self.targetpos_l += inputpos_l * remainder;
            let calcpos_l = f64::powf(1.0 / self.targetpos_l, 2.0);
            let mut inputneg_l: f64 = -input_sample_l + 1.0;
            if inputneg_l < 0.0 {
                inputneg_l = 0.0;
            }
            let mut outputneg_l: f64 = inputneg_l / 2.0;
            if outputneg_l > 1.0 {
                outputneg_l = 1.0;
            }
            inputneg_l *= inputneg_l;
            self.targetneg_l *= divisor;
            self.targetneg_l += inputneg_l * remainder;
            let calcneg_l = f64::powf(1.0 / self.targetneg_l, 2.0);
            if input_sample_l > 0.0 {
                if self.flip {
                    self.control_apos_l *= divisor;
                    self.control_apos_l += calcpos_l * remainder;
                } else {
                    self.control_bpos_l *= divisor;
                    self.control_bpos_l += calcpos_l * remainder;
                }
            } else if self.flip {
                self.control_aneg_l *= divisor;
                self.control_aneg_l += calcneg_l * remainder;
            } else {
                self.control_bneg_l *= divisor;
                self.control_bneg_l += calcneg_l * remainder;
            }
            divisor = compfactor / (1.0 + f64::abs(self.last_output_r));
            divisor /= overallscale;
            remainder = divisor;
            divisor = 1.0 - divisor;
            let mut inputpos_r: f64 = input_sample_r + 1.0;
            if inputpos_r < 0.0 {
                inputpos_r = 0.0;
            }
            let mut outputpos_r: f64 = inputpos_r / 2.0;
            if outputpos_r > 1.0 {
                outputpos_r = 1.0;
            }
            inputpos_r *= inputpos_r;
            self.targetpos_r *= divisor;
            self.targetpos_r += inputpos_r * remainder;
            let calcpos_r = f64::powf(1.0 / self.targetpos_r, 2.0);
            let mut inputneg_r: f64 = -input_sample_r + 1.0;
            if inputneg_r < 0.0 {
                inputneg_r = 0.0;
            }
            let mut outputneg_r: f64 = inputneg_r / 2.0;
            if outputneg_r > 1.0 {
                outputneg_r = 1.0;
            }
            inputneg_r *= inputneg_r;
            self.targetneg_r *= divisor;
            self.targetneg_r += inputneg_r * remainder;
            let calcneg_r = f64::powf(1.0 / self.targetneg_r, 2.0);
            if input_sample_r > 0.0 {
                if self.flip {
                    self.control_apos_r *= divisor;
                    self.control_apos_r += calcpos_r * remainder;
                } else {
                    self.control_bpos_r *= divisor;
                    self.control_bpos_r += calcpos_r * remainder;
                }
            } else if self.flip {
                self.control_aneg_r *= divisor;
                self.control_aneg_r += calcneg_r * remainder;
            } else {
                self.control_bneg_r *= divisor;
                self.control_bneg_r += calcneg_r * remainder;
            }
            let totalmultiplier_l: f64;
            let totalmultiplier_r: f64;
            if self.flip {
                totalmultiplier_l =
                    self.control_apos_l * outputpos_l + self.control_aneg_l * outputneg_l;
                totalmultiplier_r =
                    self.control_apos_r * outputpos_r + self.control_aneg_r * outputneg_r;
            } else {
                totalmultiplier_l =
                    self.control_bpos_l * outputpos_l + self.control_bneg_l * outputneg_l;
                totalmultiplier_r =
                    self.control_bpos_r * outputpos_r + self.control_bneg_r * outputneg_r;
            }
            input_sample_l *= totalmultiplier_l;
            input_sample_l /= outputgain;
            input_sample_r *= totalmultiplier_r;
            input_sample_r /= outputgain;
            if output != 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.last_output_l = input_sample_l;
            self.last_output_r = input_sample_r;
            self.flip = !self.flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
