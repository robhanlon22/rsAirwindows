//! ToneSlant · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToneSlant",
    "rstosl",
    &[
        Parameter::new("Voicing", 0.0)
            .linear(1.0, 100.0)
            .unit("taps"),
        Parameter::new("Highs", 0.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    b_l: [f64; 102],
    b_r: [f64; 102],
    f: [f64; 102],
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            b_l: [0.0; 102],
            b_r: [0.0; 102],
            f: [0.0; 102],
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_voicing, control_highs] = params;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut correction_sample_l: f64;
        let mut correction_sample_r: f64;
        let mut accumulator_sample_l: f64;
        let mut accumulator_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let overallscale = f64::from(control_voicing) * 99.0 + 1.0;
        let apply_slant = f64::from(control_highs) * 2.0 - 1.0;
        self.f[0] = 1.0 / overallscale;
        {
            let mut count: i32 = 1;
            while count < 102 {
                if f64::from(count) <= overallscale {
                    self.f[count as usize] = (1.0 - f64::from(count) / overallscale) / overallscale;
                } else {
                    self.b_l[count as usize] = 0.0;
                    self.b_r[count as usize] = 0.0;
                }
                count += 1;
            }
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            {
                let mut count: i32 = overallscale as i32;
                while count >= 0 {
                    self.b_l[(count + 1) as usize] = self.b_l[count as usize];
                    self.b_r[(count + 1) as usize] = self.b_r[count as usize];
                    count -= 1;
                }
            }
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            self.b_l[0] = {
                accumulator_sample_l = {
                    dry_sample_l = input_sample_l;
                    dry_sample_l
                };
                accumulator_sample_l
            };
            self.b_r[0] = {
                accumulator_sample_r = {
                    dry_sample_r = input_sample_r;
                    dry_sample_r
                };
                accumulator_sample_r
            };
            accumulator_sample_l *= self.f[0];
            accumulator_sample_r *= self.f[0];
            {
                let mut count: i32 = 1;
                while f64::from(count) < overallscale {
                    accumulator_sample_l += self.b_l[count as usize] * self.f[count as usize];
                    accumulator_sample_r += self.b_r[count as usize] * self.f[count as usize];
                    count += 1;
                }
            }
            correction_sample_l = input_sample_l - accumulator_sample_l * 2.0;
            correction_sample_r = input_sample_r - accumulator_sample_r * 2.0;
            input_sample_l += correction_sample_l * apply_slant;
            input_sample_r += correction_sample_r * apply_slant;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
