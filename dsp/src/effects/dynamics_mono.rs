//! DynamicsMono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "DynamicsMono",
    "rsdynn",
    &[
        Parameter::new("Comp", 0.0),
        Parameter::new("Speed", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    was_negative: bool,
    zero_cross: i32,
    gateroller: f64,
    gate: f64,
    control_apos: f64,
    control_aneg: f64,
    control_bpos: f64,
    control_bneg: f64,
    targetpos: f64,
    targetneg: f64,
    avg_a: f64,
    avg_b: f64,
    nvg_a: f64,
    nvg_b: f64,
    flip: bool,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            was_negative: false,
            zero_cross: 0,
            gateroller: 0.0,
            gate: 0.0,
            control_apos: 1.0,
            control_aneg: 1.0,
            control_bpos: 1.0,
            control_bneg: 1.0,
            targetpos: 1.0,
            targetneg: 1.0,
            avg_a: 0.0,
            avg_b: 0.0,
            nvg_a: 0.0,
            nvg_b: 0.0,
            flip: false,
            fpd: 123456789,
        };
        state.avg_a = state.avg_b;
        state.nvg_b = 0.0;
        state.nvg_a = state.nvg_b;
        state.flip = false;
        state
    }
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
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample: f64 = crate::noise::denormal(*left_sample, self.fpd);
            let dry_sample: f64 = input_sample;
            input_sample *= inputgain;
            let mut inputpos: f64 = input_sample + 1.0;
            if inputpos < 0.0 {
                inputpos = 0.0;
            }
            let mut outputpos: f64 = inputpos / 2.0;
            if outputpos > 1.0 {
                outputpos = 1.0;
            }
            inputpos *= inputpos;
            self.targetpos *= divisor;
            self.targetpos += inputpos * remainder;
            let calcpos: f64 = 1.0 / self.targetpos;
            let mut inputneg: f64 = -input_sample + 1.0;
            if inputneg < 0.0 {
                inputneg = 0.0;
            }
            let mut outputneg: f64 = inputneg / 2.0;
            if outputneg > 1.0 {
                outputneg = 1.0;
            }
            inputneg *= inputneg;
            self.targetneg *= divisor;
            self.targetneg += inputneg * remainder;
            let calcneg: f64 = 1.0 / self.targetneg;
            if input_sample > 0.0 {
                if i32::from(true) == i32::from(self.flip) {
                    self.control_apos *= divisor;
                    self.control_apos += calcpos * remainder;
                } else {
                    self.control_bpos *= divisor;
                    self.control_bpos += calcpos * remainder;
                }
            } else if i32::from(true) == i32::from(self.flip) {
                self.control_aneg *= divisor;
                self.control_aneg += calcneg * remainder;
            } else {
                self.control_bneg *= divisor;
                self.control_bneg += calcneg * remainder;
            }

            let totalmultiplier: f64 = if i32::from(true) == i32::from(self.flip) {
                self.control_apos * outputpos + self.control_aneg * outputneg
            } else {
                self.control_bpos * outputpos + self.control_bneg * outputneg
            };
            input_sample *= totalmultiplier;
            input_sample /= inputgain;
            self.flip = !self.flip;
            if dry_sample > 0.0 {
                if self.was_negative {
                    self.zero_cross = (absmax * 0.3) as i32;
                }
                self.was_negative = false;
            } else {
                self.zero_cross = i32::wrapping_add(self.zero_cross, 1);
                self.was_negative = true;
            }
            if f64::from(self.zero_cross) > absmax {
                self.zero_cross = absmax as i32;
            }
            if self.gate == 0.0 {
                if f64::abs(dry_sample) > onthreshold {
                    if self.gateroller == 0.0 {
                        self.gateroller = f64::from(self.zero_cross);
                    } else {
                        self.gateroller -= release;
                    }
                } else {
                    self.gateroller -= release;
                }
            } else if f64::abs(dry_sample) > offthreshold {
                if self.gateroller < f64::from(self.zero_cross) {
                    self.gateroller = f64::from(self.zero_cross);
                } else {
                    self.gateroller -= release;
                }
            } else {
                self.gateroller -= release;
            }
            if self.gateroller < 0.0 {
                self.gateroller = 0.0;
            }
            if self.gateroller < 1.0 {
                self.gate = self.gateroller;
                let bridgerectifier: f64 = 1.0 - f64::cos(f64::abs(input_sample));
                if input_sample > 0.0 {
                    input_sample = input_sample * self.gate + bridgerectifier * (1.0 - self.gate);
                } else {
                    input_sample = input_sample * self.gate - bridgerectifier * (1.0 - self.gate);
                }
                if self.gate == 0.0 {
                    input_sample = 0.0;
                }
            } else {
                self.gate = 1.0;
            }
            if wet != 1.0 {
                input_sample = input_sample * wet + dry_sample * (1.0 - wet);
            }

            let expon: i32 = crate::noise::exponent(f64::from(input_sample as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample += (f64::from(self.fpd) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample;
        }
    }
}
