//! PowerSag2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PowerSag2",
    "rspsah",
    &[
        Parameter::new("Range", 0.3),
        Parameter::new("Inv/Wet", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    control_l: f64,
    control_r: f64,
    gcount: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 16386),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 16386),
            control_l: 0.0,
            control_r: 0.0,
            gcount: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_range, control_inv_wet] = params;
        let depth = f64::powf(f64::from(control_range), 4.0);
        let offset: i32 = (depth * 16383.0) as i32 + 1;
        let wet = f64::from(control_inv_wet) * 2.0 - 1.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            if self.gcount < 0 || self.gcount > 16384 {
                self.gcount = 16384;
            }
            self.d_l[self.gcount as usize] = f64::abs(input_sample_l);
            self.d_r[self.gcount as usize] = f64::abs(input_sample_r);
            self.control_l += self.d_l[self.gcount as usize];
            self.control_r += self.d_r[self.gcount as usize];
            self.control_l -= self.d_l[(self.gcount + offset
                - (if self.gcount + offset > 16384 {
                    16384
                } else {
                    0
                })) as usize];
            self.control_r -= self.d_r[(self.gcount + offset
                - (if self.gcount + offset > 16384 {
                    16384
                } else {
                    0
                })) as usize];
            self.gcount -= 1;
            if self.control_l > f64::from(offset) {
                self.control_l = f64::from(offset);
            }
            if self.control_l < 0.0 {
                self.control_l = 0.0;
            }
            if self.control_r > f64::from(offset) {
                self.control_r = f64::from(offset);
            }
            if self.control_r < 0.0 {
                self.control_r = 0.0;
            }
            let mut burst: f64 = input_sample_l * (self.control_l / f64::sqrt(f64::from(offset)));
            let mut clamp: f64 = input_sample_l / (if burst == 0.0 { 1.0 } else { burst });
            clamp = clamp.clamp(0.0, 1.0);
            input_sample_l *= clamp;
            let mut difference: f64 = dry_sample_l - input_sample_l;
            if wet < 0.0 {
                dry_sample_l *= wet + 1.0;
            }
            input_sample_l = dry_sample_l - difference * wet;
            burst = input_sample_r * (self.control_r / f64::sqrt(f64::from(offset)));
            clamp = input_sample_r / (if burst == 0.0 { 1.0 } else { burst });
            clamp = clamp.clamp(0.0, 1.0);
            input_sample_r *= clamp;
            difference = dry_sample_r - input_sample_r;
            if wet < 0.0 {
                dry_sample_r *= wet + 1.0;
            }
            input_sample_r = dry_sample_r - difference * wet;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
