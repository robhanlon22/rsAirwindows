//! Weight · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Weight",
    "rswght",
    &[
        Parameter::new("Freq", 0.5).linear(20.0, 120.0).unit("Hz"),
        Parameter::new("Weight", 0.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    previous_sample_l: [f64; 9],
    previous_trend_l: [f64; 9],
    previous_sample_r: [f64; 9],
    previous_trend_r: [f64; 9],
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
        let &[control_freq, control_weight] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut target_freq = f64::from(control_freq);
        target_freq = (target_freq + 0.53) * 0.2 / f64::sqrt(overallscale);
        let mut alpha = f64::powf(target_freq, 4.0);
        let out = f64::from(control_weight);
        let res_control: f64 = out * 0.05 + 0.2;
        let beta: f64 = alpha * f64::powf(res_control, 2.0);
        alpha += (1.0 - beta) * f64::powf(target_freq, 3.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut trend: f64;
            let mut forecast: f64;
            for i in 0i32..8 {
                trend = beta * (input_sample_l - self.previous_sample_l[i as usize])
                    + (0.999 - beta) * self.previous_trend_l[i as usize];
                forecast = self.previous_sample_l[i as usize] + self.previous_trend_l[i as usize];
                input_sample_l = alpha * input_sample_l + (0.999 - alpha) * forecast;
                self.previous_sample_l[i as usize] = input_sample_l;
                self.previous_trend_l[i as usize] = trend;
                trend = beta * (input_sample_r - self.previous_sample_r[i as usize])
                    + (0.999 - beta) * self.previous_trend_r[i as usize];
                forecast = self.previous_sample_r[i as usize] + self.previous_trend_r[i as usize];
                input_sample_r = alpha * input_sample_r + (0.999 - alpha) * forecast;
                self.previous_sample_r[i as usize] = input_sample_r;
                self.previous_trend_r[i as usize] = trend;
            }
            input_sample_l *= out;
            input_sample_r *= out;
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
