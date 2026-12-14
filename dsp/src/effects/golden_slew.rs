//! GoldenSlew · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("GoldenSlew", "rsgdsl", &[Parameter::new("Slew", 0.0)]);

const THRESHOLD1: usize = 2;
const THRESHOLD2: usize = 5;
const THRESHOLD3: usize = 8;
const THRESHOLD4: usize = 11;
const THRESHOLD5: usize = 14;
const THRESHOLD6: usize = 17;
const THRESHOLD7: usize = 20;
const THRESHOLD8: usize = 23;
const THRESHOLD9: usize = 26;
const THRESHOLD10: usize = 29;
const GSLEW_TOTAL: i32 = 30;
#[derive(Debug, Default)]
struct State {
    gslew: [f64; 30],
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
        let &[control_slew] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut source = f64::powf(f64::from(1.0f32 - control_slew), 4.0) / overallscale;
        self.gslew[THRESHOLD10] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD9] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD8] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD7] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD6] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD5] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD4] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD3] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD2] = source;
        source *= 1.618033988749895;
        self.gslew[THRESHOLD1] = source;

        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            {
                let mut x: i32 = 0;
                while x < GSLEW_TOTAL {
                    if input_sample_l - self.gslew[x as usize] > self.gslew[(x + 2) as usize] {
                        input_sample_l = self.gslew[x as usize] + self.gslew[(x + 2) as usize];
                    }
                    if -(input_sample_l - self.gslew[x as usize]) > self.gslew[(x + 2) as usize] {
                        input_sample_l = self.gslew[x as usize] - self.gslew[(x + 2) as usize];
                    }
                    self.gslew[x as usize] = input_sample_l;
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
                    self.gslew[(x + 1) as usize] = input_sample_r;
                    x = i32::wrapping_add(x, 3);
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
