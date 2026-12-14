//! Pressure6Mono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "Pressure6Mono",
    "rsprm6",
    &[Parameter::new("Compres", 0.0), Parameter::new("Ratio", 1.0)],
);

#[derive(Debug)]
struct State {
    mu_comp: f64,
    mu_spd: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mu_comp: 1.0,
            mu_spd: 100.0,
            fpd: 123456789,
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_compres, control_ratio] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold: f64 = 1.0 - f64::powf(f64::from(control_compres) * 0.9, 3.0);
        let adj_spd = (f64::from(control_compres) * 92.0 + 92.0) * overallscale;
        let wet = f64::from(control_ratio) * 0.9;
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample: f64 = crate::noise::denormal(*left_sample, self.fpd);
            let dry_sample: f64 = input_sample;
            input_sample *= self.mu_comp / threshold;
            if f64::abs(input_sample) > threshold {
                self.mu_comp *= self.mu_spd;
                if threshold / f64::abs(input_sample) < threshold {
                    self.mu_comp += threshold * f64::abs(input_sample);
                } else {
                    self.mu_comp -= threshold / f64::abs(input_sample);
                }
                self.mu_comp /= self.mu_spd;
            } else {
                self.mu_comp *= self.mu_spd * self.mu_spd;
                self.mu_comp += 1.1 + threshold - f64::abs(input_sample);
                self.mu_comp /= self.mu_spd * self.mu_spd;
            }
            self.mu_comp = f64::max(f64::min(self.mu_comp, 1.0), threshold);
            input_sample *= self.mu_comp * self.mu_comp;
            self.mu_spd = f64::max(
                f64::min(
                    (self.mu_spd * (self.mu_spd - 1.0) + f64::abs(input_sample * adj_spd))
                        / self.mu_spd,
                    adj_spd * 2.0,
                ),
                adj_spd,
            );
            input_sample = dry_sample * (1.0 - wet * 1.1)
                + f64::sin(
                    (input_sample * wet)
                        .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
                ) * wet;

            let expon: i32 = crate::noise::exponent(f64::from(input_sample as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample += (f64::from(self.fpd) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample;
        }
    }
}
