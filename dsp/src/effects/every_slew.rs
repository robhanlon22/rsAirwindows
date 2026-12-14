//! EverySlew · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "EverySlew",
    "rsevsl",
    &[
        Parameter::new("Slew", 0.0),
        Parameter::new("Depth", 1.0),
        Parameter::new("Halo", 0.16),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

const THRESHOLD1: usize = 4;
const THRESHOLD2: usize = 9;
const THRESHOLD3: usize = 14;
const THRESHOLD4: usize = 19;
const THRESHOLD5: usize = 24;
const THRESHOLD6: usize = 29;
const THRESHOLD7: usize = 34;
const THRESHOLD8: usize = 39;
const THRESHOLD9: usize = 44;
const THRESHOLD10: usize = 49;
const GSLEW_TOTAL: i32 = 50;
#[derive(Debug)]
struct State {
    gslew: [f64; 50],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            gslew: [0.0; 50],
            noise: crate::noise::Stereo::default(),
        }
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
        let &[control_slew, control_depth, control_halo, control_inv_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut source = f64::powf(f64::from(1.0f32 - control_slew), 4.0) / overallscale;
        let mut stages: i32 = ((1.0 - f64::from(control_depth)) * 9.99) as i32;
        stages = i32::wrapping_mul(stages, 5);
        let halo = f64::from(control_halo);
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        let mut dry: f64 = 2.0 - f64::from(control_inv_wet) * 2.0;
        if dry > 1.0 {
            dry = 1.0;
        }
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
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            {
                let mut x: i32 = stages;
                while x < GSLEW_TOTAL {
                    if input_sample_l
                        - self.gslew[x as usize]
                        - (self.gslew[x as usize] - self.gslew[(x + 2) as usize])
                            * 0.6180339887498949
                        > self.gslew[(x + 4) as usize]
                    {
                        input_sample_l = self.gslew[x as usize]
                            - (self.gslew[x as usize] - self.gslew[(x + 2) as usize]) * halo
                            + self.gslew[(x + 4) as usize] * (1.0 - halo);
                    }
                    if -(input_sample_l
                        - self.gslew[x as usize]
                        - (self.gslew[x as usize] - self.gslew[(x + 2) as usize])
                            * 0.6180339887498949)
                        > self.gslew[(x + 4) as usize]
                    {
                        input_sample_l = self.gslew[x as usize]
                            - (self.gslew[x as usize] - self.gslew[(x + 2) as usize]) * halo * 0.78
                            - self.gslew[(x + 4) as usize] * (1.0 - halo * 0.78);
                    }
                    self.gslew[(x + 2) as usize] = self.gslew[x as usize] * (1.0 - halo);
                    self.gslew[x as usize] = input_sample_l;
                    if input_sample_r
                        - self.gslew[(x + 1) as usize]
                        - (self.gslew[(x + 1) as usize] - self.gslew[(x + 3) as usize])
                            * 0.6180339887498949
                        > self.gslew[(x + 4) as usize]
                    {
                        input_sample_r = self.gslew[(x + 1) as usize]
                            - (self.gslew[(x + 1) as usize] - self.gslew[(x + 3) as usize]) * halo
                            + self.gslew[(x + 4) as usize] * (1.0 - halo);
                    }
                    if -(input_sample_r
                        - self.gslew[(x + 1) as usize]
                        - (self.gslew[(x + 1) as usize] - self.gslew[(x + 3) as usize])
                            * 0.6180339887498949)
                        > self.gslew[(x + 4) as usize]
                    {
                        input_sample_r = self.gslew[(x + 1) as usize]
                            - (self.gslew[(x + 1) as usize] - self.gslew[(x + 3) as usize])
                                * halo
                                * 0.78
                            - self.gslew[(x + 4) as usize] * (1.0 - halo * 0.78);
                    }
                    self.gslew[(x + 3) as usize] = self.gslew[(x + 1) as usize] * (1.0 - halo);
                    self.gslew[(x + 1) as usize] = input_sample_r;
                    x = i32::wrapping_add(x, 5);
                }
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
