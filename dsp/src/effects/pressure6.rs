//! Pressure6 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pressure6",
    "rsprs6",
    &[Parameter::new("Compres", 0.0), Parameter::new("Ratio", 1.0)],
);

#[derive(Debug)]
struct State {
    mu_comp: f64,
    mu_spd: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mu_comp: 1.0,
            mu_spd: 100.0,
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
        let &[control_compres, control_ratio] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold: f64 = 1.0 - f64::powf(f64::from(control_compres) * 0.9, 3.0);
        let adj_spd = (f64::from(control_compres) * 92.0 + 92.0) * overallscale;
        let wet = f64::from(control_ratio) * 0.9;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut input_sample = f64::abs(input_sample_l);
            if f64::abs(input_sample_r) > input_sample {
                input_sample = f64::abs(input_sample_r);
            }
            input_sample *= self.mu_comp / threshold;
            input_sample_l *= self.mu_comp / threshold;
            input_sample_r *= self.mu_comp / threshold;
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
            input_sample_l *= self.mu_comp * self.mu_comp;
            input_sample_r *= self.mu_comp * self.mu_comp;
            self.mu_spd = f64::max(
                f64::min(
                    (self.mu_spd * (self.mu_spd - 1.0) + f64::abs(input_sample * adj_spd))
                        / self.mu_spd,
                    adj_spd * 2.0,
                ),
                adj_spd,
            );
            input_sample_l = dry_sample_l * (1.0 - wet * 1.1)
                + f64::sin(
                    (input_sample_l * wet)
                        .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
                ) * wet;
            input_sample_r = dry_sample_r * (1.0 - wet * 1.1)
                + f64::sin(
                    (input_sample_r * wet)
                        .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
                ) * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
