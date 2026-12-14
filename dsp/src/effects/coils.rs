//! Coils · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Coils",
    "rscoil",
    &[
        Parameter::new("Saturat", 0.0),
        Parameter::new("Core DC", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    figure_l: [f64; 9],
    figure_r: [f64; 9],
    noise: crate::noise::Stereo,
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
        let &[control_saturat, control_core_dc, control_dry_wet] = params;
        let mut boost: f64 = 1.0 - f64::powf(f64::from(control_saturat), 2.0);
        if boost < 0.001 {
            boost = 0.001;
        }
        self.figure_l[0] = {
            self.figure_r[0] = 600.0 / sample_rate;
            self.figure_r[0]
        };
        self.figure_l[1] = {
            self.figure_r[1] = 0.023;
            self.figure_r[1]
        };
        let offset = f64::from(control_core_dc) * 2.0 - 1.0;
        let sin_offset = f64::sin(offset);
        let wet = f64::from(control_dry_wet);
        let k = f64::tan(std::f64::consts::PI * self.figure_r[0]);
        let norm: f64 = 1.0 / (1.0 + k / self.figure_r[1] + k * k);
        self.figure_l[2] = {
            self.figure_r[2] = k / self.figure_r[1] * norm;
            self.figure_r[2]
        };
        self.figure_l[4] = {
            self.figure_r[4] = -self.figure_r[2];
            self.figure_r[4]
        };
        self.figure_l[5] = {
            self.figure_r[5] = 2.0 * (k * k - 1.0) * norm;
            self.figure_r[5]
        };
        self.figure_l[6] = {
            self.figure_r[6] = (1.0 - k / self.figure_r[1] + k * k) * norm;
            self.figure_r[6]
        };
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut temp_sample: f64 = input_sample_l * self.figure_l[2] + self.figure_l[7];
            self.figure_l[7] = -(temp_sample * self.figure_l[5]) + self.figure_l[8];
            self.figure_l[8] = input_sample_l * self.figure_l[4] - temp_sample * self.figure_l[6];
            input_sample_l = temp_sample
                + (f64::sin((dry_sample_l - temp_sample) / boost + offset) - sin_offset) * boost;
            temp_sample = input_sample_r * self.figure_r[2] + self.figure_r[7];
            self.figure_r[7] = -(temp_sample * self.figure_r[5]) + self.figure_r[8];
            self.figure_r[8] = input_sample_r * self.figure_r[4] - temp_sample * self.figure_r[6];
            input_sample_r = temp_sample
                + (f64::sin((dry_sample_r - temp_sample) / boost + offset) - sin_offset) * boost;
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
