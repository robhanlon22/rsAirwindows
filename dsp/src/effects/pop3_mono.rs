//! Pop3Mono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "Pop3Mono",
    "rspope",
    &[
        Parameter::new("Thresld", 1.0),
        Parameter::new("C Ratio", 0.5),
        Parameter::new("C Atk", 0.5),
        Parameter::new("C Rls", 0.5),
        Parameter::new("Thresld", 0.0),
        Parameter::new("G Ratio", 0.5),
        Parameter::new("G Sust", 0.5),
        Parameter::new("G Rls", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    pop_comp: f64,
    pop_gate: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pop_comp: 1.0,
            pop_gate: 1.0,
            fpd: 123456789,
        }
    }
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_thresld, control_c_ratio, control_c_atk, control_c_rls, control_thresld4, control_g_ratio, control_g_sust, control_g_rls] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let comp_thresh = f64::powf(f64::from(control_thresld), 4.0);
        let comp_ratio: f64 = 1.0 - f64::powf(1.0 - f64::from(control_c_ratio), 2.0);
        let comp_attack: f64 =
            1.0 / ((f64::powf(f64::from(control_c_atk), 3.0) * 5000.0 + 500.0) * overallscale);
        let comp_release: f64 =
            1.0 / ((f64::powf(f64::from(control_c_rls), 5.0) * 50000.0 + 500.0) * overallscale);
        let gate_thresh = f64::powf(f64::from(control_thresld4), 4.0);
        let gate_ratio: f64 = 1.0 - f64::powf(1.0 - f64::from(control_g_ratio), 2.0);
        let gate_sustain: f64 =
            std::f64::consts::FRAC_PI_2 * f64::powf(f64::from(control_g_sust) + 1.0, 4.0);
        let gate_release: f64 =
            1.0 / ((f64::powf(f64::from(control_g_rls), 5.0) * 500000.0 + 500.0) * overallscale);
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample: f64 = crate::noise::denormal(*left_sample, self.fpd);
            if f64::abs(input_sample) > comp_thresh {
                self.pop_comp -= self.pop_comp * comp_attack;
                self.pop_comp += comp_thresh / f64::abs(input_sample) * comp_attack;
            } else {
                self.pop_comp = self.pop_comp * (1.0 - comp_release) + comp_release;
            }
            if f64::abs(input_sample) > gate_thresh {
                self.pop_gate = gate_sustain;
            } else {
                self.pop_gate *= 1.0 - gate_release;
            }
            if self.pop_gate < 0.0 {
                self.pop_gate = 0.0;
            }
            self.pop_comp = self.pop_comp.clamp(0.0, 1.0);
            input_sample *= 1.0 - comp_ratio + self.pop_comp * comp_ratio;
            if self.pop_gate < std::f64::consts::FRAC_PI_2 {
                input_sample *= 1.0 - gate_ratio + f64::sin(self.pop_gate) * gate_ratio;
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
