//! Dynamics · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dynamics",
    "rsdynm",
    &[
        Parameter::new("Comp", 0.0),
        Parameter::new("Speed", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    was_negative_l: bool,
    zero_cross_l: i32,
    gateroller_l: f64,
    gate_l: f64,
    was_negative_r: bool,
    zero_cross_r: i32,
    gateroller_r: f64,
    gate_r: f64,
    control_apos_l: f64,
    control_aneg_l: f64,
    control_bpos_l: f64,
    control_bneg_l: f64,
    targetpos_l: f64,
    targetneg_l: f64,
    avg_la: f64,
    avg_lb: f64,
    nvg_la: f64,
    nvg_lb: f64,
    control_apos_r: f64,
    control_aneg_r: f64,
    control_bpos_r: f64,
    control_bneg_r: f64,
    targetpos_r: f64,
    targetneg_r: f64,
    avg_ra: f64,
    avg_rb: f64,
    nvg_ra: f64,
    nvg_rb: f64,
    flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            was_negative_l: false,
            zero_cross_l: 0,
            gateroller_l: 0.0,
            gate_l: 0.0,
            was_negative_r: false,
            zero_cross_r: 0,
            gateroller_r: 0.0,
            gate_r: 0.0,
            control_apos_l: 1.0,
            control_aneg_l: 1.0,
            control_bpos_l: 1.0,
            control_bneg_l: 1.0,
            targetpos_l: 1.0,
            targetneg_l: 1.0,
            avg_la: 0.0,
            avg_lb: 0.0,
            nvg_la: 0.0,
            nvg_lb: 0.0,
            control_apos_r: 1.0,
            control_aneg_r: 1.0,
            control_bpos_r: 1.0,
            control_bneg_r: 1.0,
            targetpos_r: 1.0,
            targetneg_r: 1.0,
            avg_ra: 0.0,
            avg_rb: 0.0,
            nvg_ra: 0.0,
            nvg_rb: 0.0,
            flip: false,
            noise: crate::noise::Stereo::default(),
        };
        state.avg_la = state.avg_lb;
        state.nvg_lb = 0.0;
        state.nvg_la = state.nvg_lb;
        state.avg_rb = 0.0;
        state.avg_ra = state.avg_rb;
        state.nvg_rb = 0.0;
        state.nvg_ra = state.nvg_rb;
        state.flip = false;
        state
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_comp, control_speed, control_gate, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let inputgain = f64::powf(f64::from(control_comp), 5.0) * 35.0 + 1.0;
        let mut divisor = f64::powf(f64::from(control_speed), 4.0) * 0.01 + 0.0005;
        divisor /= overallscale;
        let remainder: f64 = divisor;
        divisor = 1.0 - divisor;
        let onthreshold = f64::powf(f64::from(control_gate), 3.0) / 3.0 + 0.00018;
        let offthreshold: f64 = onthreshold * 1.1;
        let release: f64 = 0.028331119964586;
        let absmax: f64 = 220.9;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= inputgain;
            let mut inputpos: f64 = input_sample_l + 1.0;
            if inputpos < 0.0 {
                inputpos = 0.0;
            }
            let mut outputpos: f64 = inputpos / 2.0;
            if outputpos > 1.0 {
                outputpos = 1.0;
            }
            inputpos *= inputpos;
            self.targetpos_l *= divisor;
            self.targetpos_l += inputpos * remainder;
            let mut calcpos: f64 = 1.0 / self.targetpos_l;
            let mut inputneg: f64 = -input_sample_l + 1.0;
            if inputneg < 0.0 {
                inputneg = 0.0;
            }
            let mut outputneg: f64 = inputneg / 2.0;
            if outputneg > 1.0 {
                outputneg = 1.0;
            }
            inputneg *= inputneg;
            self.targetneg_l *= divisor;
            self.targetneg_l += inputneg * remainder;
            let mut calcneg: f64 = 1.0 / self.targetneg_l;
            if input_sample_l > 0.0 {
                if i32::from(true) == i32::from(self.flip) {
                    self.control_apos_l *= divisor;
                    self.control_apos_l += calcpos * remainder;
                } else {
                    self.control_bpos_l *= divisor;
                    self.control_bpos_l += calcpos * remainder;
                }
            } else if i32::from(true) == i32::from(self.flip) {
                self.control_aneg_l *= divisor;
                self.control_aneg_l += calcneg * remainder;
            } else {
                self.control_bneg_l *= divisor;
                self.control_bneg_l += calcneg * remainder;
            }
            let mut totalmultiplier: f64;
            if i32::from(true) == i32::from(self.flip) {
                totalmultiplier = self.control_apos_l * outputpos + self.control_aneg_l * outputneg;
            } else {
                totalmultiplier = self.control_bpos_l * outputpos + self.control_bneg_l * outputneg;
            }
            input_sample_l *= totalmultiplier;
            input_sample_l /= inputgain;
            input_sample_r *= inputgain;
            inputpos = input_sample_r + 1.0;
            if inputpos < 0.0 {
                inputpos = 0.0;
            }
            outputpos = inputpos / 2.0;
            if outputpos > 1.0 {
                outputpos = 1.0;
            }
            inputpos *= inputpos;
            self.targetpos_r *= divisor;
            self.targetpos_r += inputpos * remainder;
            calcpos = 1.0 / self.targetpos_r;
            inputneg = -input_sample_r + 1.0;
            if inputneg < 0.0 {
                inputneg = 0.0;
            }
            outputneg = inputneg / 2.0;
            if outputneg > 1.0 {
                outputneg = 1.0;
            }
            inputneg *= inputneg;
            self.targetneg_r *= divisor;
            self.targetneg_r += inputneg * remainder;
            calcneg = 1.0 / self.targetneg_r;
            if input_sample_r > 0.0 {
                if i32::from(true) == i32::from(self.flip) {
                    self.control_apos_r *= divisor;
                    self.control_apos_r += calcpos * remainder;
                } else {
                    self.control_bpos_r *= divisor;
                    self.control_bpos_r += calcpos * remainder;
                }
            } else if i32::from(true) == i32::from(self.flip) {
                self.control_aneg_r *= divisor;
                self.control_aneg_r += calcneg * remainder;
            } else {
                self.control_bneg_r *= divisor;
                self.control_bneg_r += calcneg * remainder;
            }
            if i32::from(true) == i32::from(self.flip) {
                totalmultiplier = self.control_apos_r * outputpos + self.control_aneg_r * outputneg;
            } else {
                totalmultiplier = self.control_bpos_r * outputpos + self.control_bneg_r * outputneg;
            }
            input_sample_r *= totalmultiplier;
            input_sample_r /= inputgain;
            self.flip = !self.flip;
            if dry_sample_l > 0.0 {
                if self.was_negative_l {
                    self.zero_cross_l = (absmax * 0.3) as i32;
                }
                self.was_negative_l = false;
            } else {
                self.zero_cross_l = i32::wrapping_add(self.zero_cross_l, 1);
                self.was_negative_l = true;
            }
            if dry_sample_r > 0.0 {
                if self.was_negative_r {
                    self.zero_cross_r = (absmax * 0.3) as i32;
                }
                self.was_negative_r = false;
            } else {
                self.zero_cross_r = i32::wrapping_add(self.zero_cross_r, 1);
                self.was_negative_r = true;
            }
            if f64::from(self.zero_cross_l) > absmax {
                self.zero_cross_l = absmax as i32;
            }
            if f64::from(self.zero_cross_r) > absmax {
                self.zero_cross_r = absmax as i32;
            }
            if self.gate_l == 0.0 {
                if f64::abs(dry_sample_l) > onthreshold {
                    if self.gateroller_l == 0.0 {
                        self.gateroller_l = f64::from(self.zero_cross_l);
                    } else {
                        self.gateroller_l -= release;
                    }
                } else {
                    self.gateroller_l -= release;
                }
            } else if f64::abs(dry_sample_l) > offthreshold {
                if self.gateroller_l < f64::from(self.zero_cross_l) {
                    self.gateroller_l = f64::from(self.zero_cross_l);
                } else {
                    self.gateroller_l -= release;
                }
            } else {
                self.gateroller_l -= release;
            }
            if self.gate_r == 0.0 {
                if f64::abs(dry_sample_r) > onthreshold {
                    if self.gateroller_r == 0.0 {
                        self.gateroller_r = f64::from(self.zero_cross_r);
                    } else {
                        self.gateroller_r -= release;
                    }
                } else {
                    self.gateroller_r -= release;
                }
            } else if f64::abs(dry_sample_r) > offthreshold {
                if self.gateroller_r < f64::from(self.zero_cross_r) {
                    self.gateroller_r = f64::from(self.zero_cross_r);
                } else {
                    self.gateroller_r -= release;
                }
            } else {
                self.gateroller_r -= release;
            }
            if self.gateroller_l < 0.0 {
                self.gateroller_l = 0.0;
            }
            if self.gateroller_r < 0.0 {
                self.gateroller_r = 0.0;
            }
            if self.gateroller_l < 1.0 {
                self.gate_l = self.gateroller_l;
                let bridgerectifier: f64 = 1.0 - f64::cos(f64::abs(input_sample_l));
                if input_sample_l > 0.0 {
                    input_sample_l =
                        input_sample_l * self.gate_l + bridgerectifier * (1.0 - self.gate_l);
                } else {
                    input_sample_l =
                        input_sample_l * self.gate_l - bridgerectifier * (1.0 - self.gate_l);
                }
                if self.gate_l == 0.0 {
                    input_sample_l = 0.0;
                }
            } else {
                self.gate_l = 1.0;
            }
            if self.gateroller_r < 1.0 {
                self.gate_r = self.gateroller_r;
                let bridgerectifier: f64 = 1.0 - f64::cos(f64::abs(input_sample_r));
                if input_sample_r > 0.0 {
                    input_sample_r =
                        input_sample_r * self.gate_r + bridgerectifier * (1.0 - self.gate_r);
                } else {
                    input_sample_r =
                        input_sample_r * self.gate_r - bridgerectifier * (1.0 - self.gate_r);
                }
                if self.gate_r == 0.0 {
                    input_sample_r = 0.0;
                }
            } else {
                self.gate_r = 1.0;
            }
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
