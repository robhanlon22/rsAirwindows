//! Creature · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Creature",
    "rscrea",
    &[
        Parameter::new("Drive", 0.26),
        Parameter::new("Depth", 0.26),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    slew_l: [f64; 102],
    slew_r: [f64; 102],
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            slew_l: [0.0; 102],
            slew_r: [0.0; 102],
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
        let &[control_drive, control_depth, control_inv_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let source: f64 = 1.0 - f64::powf(1.0 - f64::from(control_drive), 5.0);
        let stages: i32 =
            (f64::powf(f64::from(control_depth), 2.0) * 32.0 * f64::sqrt(overallscale) + 1.0)
                as i32;
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        let mut dry: f64 = 2.0 - f64::from(control_inv_wet) * 2.0;
        if dry > 1.0 {
            dry = 1.0;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            {
                let mut x: i32 = 0;
                while x < stages {
                    input_sample_l = (self.slew_l[x as usize]
                        + f64::sin(self.slew_l[x as usize] - input_sample_l) * 0.5)
                        * source;
                    self.slew_l[x as usize] = input_sample_l * 0.5;
                    input_sample_r = (self.slew_r[x as usize]
                        + f64::sin(self.slew_r[x as usize] - input_sample_r) * 0.5)
                        * source;
                    self.slew_r[x as usize] = input_sample_r * 0.5;
                    x += 1;
                }
            }
            if stages % 2 > 0 {
                input_sample_l = -input_sample_l;
                input_sample_r = -input_sample_r;
            }
            input_sample_l *= wet;
            input_sample_r *= wet;
            dry_sample_l *= dry;
            dry_sample_r *= dry;
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
