//! ButterComp · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ButterComp",
    "rsbtcp",
    &[
        Parameter::new("Compress", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    control_apos_l: f64,
    control_aneg_l: f64,
    targetpos_l: f64,
    targetneg_l: f64,
    control_apos_r: f64,
    control_aneg_r: f64,
    targetpos_r: f64,
    targetneg_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            control_apos_l: 1.0,
            control_aneg_l: 1.0,
            targetpos_l: 1.0,
            targetneg_l: 1.0,
            control_apos_r: 1.0,
            control_aneg_r: 1.0,
            targetpos_r: 1.0,
            targetneg_r: 1.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_compress, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut inputpos_l: f64;
        let mut inputneg_l: f64;
        let mut calcpos_l: f64;
        let mut calcneg_l: f64;
        let mut outputpos_l: f64;
        let mut outputneg_l: f64;
        let mut totalmultiplier_l: f64;
        let mut input_sample_l: f64;
        let mut dry_sample_l: f64;
        let mut inputpos_r: f64;
        let mut inputneg_r: f64;
        let mut calcpos_r: f64;
        let mut calcneg_r: f64;
        let mut outputpos_r: f64;
        let mut outputneg_r: f64;
        let mut totalmultiplier_r: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_r: f64;
        let inputgain = f64::powf(10.0, f64::from(control_compress) * 14.0 / 20.0);
        let wet = f64::from(control_dry_wet);
        let mut outputgain: f64 = inputgain;
        outputgain -= 1.0;
        outputgain /= 1.5;
        outputgain += 1.0;
        let mut divisor: f64 = 0.012 * (f64::from(control_compress) / 135.0);
        divisor /= overallscale;
        let remainder: f64 = divisor;
        divisor = 1.0 - divisor;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            input_sample_l *= inputgain;
            input_sample_r *= inputgain;
            inputpos_l = input_sample_l + 1.0;
            if inputpos_l < 0.0 {
                inputpos_l = 0.0;
            }
            outputpos_l = inputpos_l / 2.0;
            if outputpos_l > 1.0 {
                outputpos_l = 1.0;
            }
            inputpos_l *= inputpos_l;
            self.targetpos_l *= divisor;
            self.targetpos_l += inputpos_l * remainder;
            calcpos_l = f64::powf(1.0 / self.targetpos_l, 2.0);
            inputneg_l = -input_sample_l + 1.0;
            if inputneg_l < 0.0 {
                inputneg_l = 0.0;
            }
            outputneg_l = inputneg_l / 2.0;
            if outputneg_l > 1.0 {
                outputneg_l = 1.0;
            }
            inputneg_l *= inputneg_l;
            self.targetneg_l *= divisor;
            self.targetneg_l += inputneg_l * remainder;
            calcneg_l = f64::powf(1.0 / self.targetneg_l, 2.0);
            inputpos_r = input_sample_r + 1.0;
            if inputpos_r < 0.0 {
                inputpos_r = 0.0;
            }
            outputpos_r = inputpos_r / 2.0;
            if outputpos_r > 1.0 {
                outputpos_r = 1.0;
            }
            inputpos_r *= inputpos_r;
            self.targetpos_r *= divisor;
            self.targetpos_r += inputpos_r * remainder;
            calcpos_r = f64::powf(1.0 / self.targetpos_r, 2.0);
            inputneg_r = -input_sample_r + 1.0;
            if inputneg_r < 0.0 {
                inputneg_r = 0.0;
            }
            outputneg_r = inputneg_r / 2.0;
            if outputneg_r > 1.0 {
                outputneg_r = 1.0;
            }
            inputneg_r *= inputneg_r;
            self.targetneg_r *= divisor;
            self.targetneg_r += inputneg_r * remainder;
            calcneg_r = f64::powf(1.0 / self.targetneg_r, 2.0);
            if input_sample_l > 0.0 {
                self.control_apos_l *= divisor;
                self.control_apos_l += calcpos_l * remainder;
            } else {
                self.control_aneg_l *= divisor;
                self.control_aneg_l += calcneg_l * remainder;
            }
            if input_sample_r > 0.0 {
                self.control_apos_r *= divisor;
                self.control_apos_r += calcpos_r * remainder;
            } else {
                self.control_aneg_r *= divisor;
                self.control_aneg_r += calcneg_r * remainder;
            }
            totalmultiplier_l =
                self.control_apos_l * outputpos_l + self.control_aneg_l * outputneg_l;
            totalmultiplier_r =
                self.control_apos_r * outputpos_r + self.control_aneg_r * outputneg_r;
            input_sample_l *= totalmultiplier_l;
            input_sample_l /= outputgain;
            input_sample_r *= totalmultiplier_r;
            input_sample_r /= outputgain;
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
