//! Beam · Airwindows (MIT)
use crate::{noise::RESOLUTIONS, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Beam",
    "rsbeam",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("Focus", 0.5),
        Parameter::new("DeRez", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    last_sample_l: [f32; 100],
    last_sample_r: [f32; 100],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last_sample_l: [0.0; 100],
            last_sample_r: [0.0; 100],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_quant, control_focus, control_de_rez] = params;
        let sonority: f32 = (f64::from(control_focus) * 1.618033988749895) as f32;
        let overallscale = crate::math::scale(sample_rate);
        let mut depth: i32 = (17.0 * overallscale) as i32;
        depth = depth.clamp(3, 98);
        let mut scale_factor = if RESOLUTIONS.index(control_quant) == 1 {
            8_388_608.0_f32
        } else {
            32_768.0_f32
        };
        let derez: f32 = control_de_rez;
        if f64::from(derez) > 0.0 {
            scale_factor =
                (f64::from(scale_factor) * (f64::powf(1.0 - f64::from(derez), 6.0))) as f32;
        }
        if f64::from(scale_factor) < 0.0001 {
            scale_factor = 0.0001f32;
        }
        let mut out_scale: f32 = scale_factor;
        if f64::from(out_scale) < 8.0 {
            out_scale = 8.0f32;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            input_sample_l = crate::noise::denormal(input_sample_l, self.noise.left);
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_r = crate::noise::denormal(input_sample_r, self.noise.right);
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_l *= f64::from(scale_factor);
            input_sample_r *= f64::from(scale_factor);
            let mut quant_a: i32 = f64::floor(input_sample_l) as i32;
            let mut quant_b: i32 = f64::floor(input_sample_l + 1.0) as i32;
            let mut expected_slew_a: f32 = 0.0f32;
            {
                let mut x: i32 = 0;
                while x < depth {
                    expected_slew_a +=
                        self.last_sample_l[(x + 1) as usize] - self.last_sample_l[x as usize];
                    x += 1;
                }
            }
            let mut expected_slew_b: f32 = expected_slew_a;
            expected_slew_a += self.last_sample_l[0] - quant_a as f32;
            expected_slew_b += self.last_sample_l[0] - quant_b as f32;
            let mut clamp: f32 = sonority;
            if f64::abs(input_sample_l) < f64::from(sonority) {
                clamp = f64::abs(input_sample_l) as f32;
            }
            let mut test_a: f32 =
                f64::abs(f64::abs(f64::from(expected_slew_a)) - f64::from(clamp)) as f32;
            let mut test_b: f32 =
                f64::abs(f64::abs(f64::from(expected_slew_b)) - f64::from(clamp)) as f32;
            if test_a < test_b {
                input_sample_l = f64::from(quant_a);
            } else {
                input_sample_l = f64::from(quant_b);
            }
            {
                let mut x: i32 = depth;
                while x >= 0 {
                    self.last_sample_l[(x + 1) as usize] = self.last_sample_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l[0] = input_sample_l as f32;
            quant_a = f64::floor(input_sample_r) as i32;
            quant_b = f64::floor(input_sample_r + 1.0) as i32;
            expected_slew_a = 0.0f32;
            {
                let mut x: i32 = 0;
                while x < depth {
                    expected_slew_a +=
                        self.last_sample_r[(x + 1) as usize] - self.last_sample_r[x as usize];
                    x += 1;
                }
            }
            expected_slew_b = expected_slew_a;
            expected_slew_a += self.last_sample_r[0] - quant_a as f32;
            expected_slew_b += self.last_sample_r[0] - quant_b as f32;
            clamp = sonority;
            if f64::abs(input_sample_r) < f64::from(sonority) {
                clamp = f64::abs(input_sample_r) as f32;
            }
            test_a = f64::abs(f64::abs(f64::from(expected_slew_a)) - f64::from(clamp)) as f32;
            test_b = f64::abs(f64::abs(f64::from(expected_slew_b)) - f64::from(clamp)) as f32;
            if test_a < test_b {
                input_sample_r = f64::from(quant_a);
            } else {
                input_sample_r = f64::from(quant_b);
            }
            {
                let mut x: i32 = depth;
                while x >= 0 {
                    self.last_sample_r[(x + 1) as usize] = self.last_sample_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r[0] = input_sample_r as f32;
            input_sample_l /= f64::from(out_scale);
            input_sample_r /= f64::from(out_scale);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
