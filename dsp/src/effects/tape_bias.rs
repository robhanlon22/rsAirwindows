//! TapeBias · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("TapeBias", "rstpbs", &[Parameter::new("Bias", 0.5)]);

const THRESHOLD1: usize = 2;
const THRESHOLD2: usize = 5;
const THRESHOLD3: usize = 8;
const THRESHOLD4: usize = 11;
const THRESHOLD5: usize = 14;
const THRESHOLD6: usize = 17;
const THRESHOLD7: usize = 20;
const THRESHOLD8: usize = 23;
const THRESHOLD9: usize = 26;
const GSLEW_TOTAL: i32 = 27;
#[derive(Debug, Default)]
struct State {
    gslew: [f64; 27],
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_bias] = params;
        let overallscale = crate::math::scale(sample_rate);
        let bias = f64::from(control_bias) * 2.0 - 1.0;
        let mut under_bias = f64::powf(bias, 4.0) * 0.25 / overallscale;
        let mut over_bias = f64::powf(1.0 - bias, 3.0) / overallscale;
        if bias > 0.0 {
            under_bias = 0.0;
        }
        if bias < 0.0 {
            over_bias = 1.0 / overallscale;
        }
        self.gslew[THRESHOLD9] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD8] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD7] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD6] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD5] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD4] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD3] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD2] = over_bias;
        over_bias *= 1.618033988749895;
        self.gslew[THRESHOLD1] = over_bias;

        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut x: i32 = 0;
                while x < GSLEW_TOTAL {
                    if under_bias > 0.0 {
                        let mut stuck: f64 =
                            f64::abs(input_sample_l - self.gslew[x as usize] / 0.975) / under_bias;
                        if stuck < 1.0 {
                            input_sample_l = input_sample_l * stuck
                                + self.gslew[x as usize] / 0.975 * (1.0 - stuck);
                        }
                        stuck = f64::abs(input_sample_r - self.gslew[(x + 1) as usize] / 0.975)
                            / under_bias;
                        if stuck < 1.0 {
                            input_sample_r = input_sample_r * stuck
                                + self.gslew[(x + 1) as usize] / 0.975 * (1.0 - stuck);
                        }
                    }
                    if input_sample_l - self.gslew[x as usize] > self.gslew[(x + 2) as usize] {
                        input_sample_l = self.gslew[x as usize] + self.gslew[(x + 2) as usize];
                    }
                    if -(input_sample_l - self.gslew[x as usize]) > self.gslew[(x + 2) as usize] {
                        input_sample_l = self.gslew[x as usize] - self.gslew[(x + 2) as usize];
                    }
                    self.gslew[x as usize] = input_sample_l * 0.975;
                    if input_sample_r - self.gslew[(x + 1) as usize] > self.gslew[(x + 2) as usize]
                    {
                        input_sample_r =
                            self.gslew[(x + 1) as usize] + self.gslew[(x + 2) as usize];
                    }
                    if -(input_sample_r - self.gslew[(x + 1) as usize])
                        > self.gslew[(x + 2) as usize]
                    {
                        input_sample_r =
                            self.gslew[(x + 1) as usize] - self.gslew[(x + 2) as usize];
                    }
                    self.gslew[(x + 1) as usize] = input_sample_r * 0.975;
                    x = i32::wrapping_add(x, 3);
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
