//! AngleFilter · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "AngleFilter",
    "rsangf",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Hard", 0.5),
        Parameter::new("Reso", 0.0),
        Parameter::new("Poles", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    primary_a: f64,
    primary_b: f64,
    secondary_a: f64,
    secondary_b: f64,
    tertiary_a: f64,
    tertiary_b: f64,
    iir_position_l: [f64; 37],
    iir_angle_l: [f64; 37],
    iir_position_r: [f64; 37],
    iir_angle_r: [f64; 37],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            primary_a: 0.0,
            primary_b: 0.0,
            secondary_a: 0.0,
            secondary_b: 0.0,
            tertiary_a: 0.0,
            tertiary_b: 0.0,
            iir_position_l: [0.0; 37],
            iir_angle_l: [0.0; 37],
            iir_position_r: [0.0; 37],
            iir_angle_r: [0.0; 37],
            noise: crate::noise::Stereo::default(),
        };
        state.primary_a = state.primary_b;
        state.secondary_b = 0.0;
        state.secondary_a = state.secondary_b;
        state.tertiary_b = 0.0;
        state.tertiary_a = state.tertiary_b;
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
        let &[control_freq, control_hard, control_reso, control_poles] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.primary_a = self.primary_b;
        self.primary_b = f64::powf(f64::from(control_freq), overallscale + 2.0);
        self.secondary_a = self.secondary_b;
        self.secondary_b = f64::from(control_hard);
        self.tertiary_a = self.tertiary_b;
        self.tertiary_b = f64::min(self.primary_b + f64::from(control_reso), 1.0);
        let poles = f64::from(control_poles);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let primary: f64 = self.primary_a * temp + self.primary_b * (1.0 - temp);
            let secondary: f64 = self.secondary_a * temp + self.secondary_b * (1.0 - temp);
            let tertiary: f64 = self.tertiary_a * temp + self.tertiary_b * (1.0 - temp);
            // Keep the pole coefficient within its full-scale modulation
            // range, allowing the original overshoot up to 1.5. Beyond
            // that range the angle and position can amplify each other.
            let max_ft = (primary + 0.5).max(1.0);
            {
                let mut count: i32 = 0;
                while f64::from(count) < poles * 32.0 {
                    let mut ft: f64 =
                        (primary + input_sample_l.abs() * (secondary - 0.5)).clamp(0.0, max_ft);
                    let mut fr: f64 = ft * (1.0 - tertiary) + tertiary;
                    self.iir_angle_l[count as usize] = self.iir_angle_l[count as usize]
                        * (1.0 - ft)
                        + (input_sample_l - self.iir_position_l[count as usize]) * ft;
                    input_sample_l = (self.iir_position_l[count as usize]
                        + self.iir_angle_l[count as usize] * ft * fr)
                        * (1.0 - ft)
                        + input_sample_l * ft;
                    self.iir_position_l[count as usize] = (self.iir_position_l[count as usize]
                        + self.iir_angle_l[count as usize] * ft * fr)
                        * (1.0 - ft)
                        + input_sample_l * ft;
                    ft = (primary + input_sample_r.abs() * (secondary - 0.5)).clamp(0.0, max_ft);
                    fr = ft * (1.0 - tertiary) + tertiary;
                    self.iir_angle_r[count as usize] = self.iir_angle_r[count as usize]
                        * (1.0 - ft)
                        + (input_sample_r - self.iir_position_r[count as usize]) * ft;
                    input_sample_r = (self.iir_position_r[count as usize]
                        + self.iir_angle_r[count as usize] * ft * fr)
                        * (1.0 - ft)
                        + input_sample_r * ft;
                    self.iir_position_r[count as usize] = (self.iir_position_r[count as usize]
                        + self.iir_angle_r[count as usize] * ft * fr)
                        * (1.0 - ft)
                        + input_sample_r * ft;
                    count += 1;
                }
            }
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
