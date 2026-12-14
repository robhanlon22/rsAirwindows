//! Flutter2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Flutter2",
    "rsfluu",
    &[
        Parameter::new("Flutter", 0.5),
        Parameter::new("Speed", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    sweep_l: f64,
    sweep_r: f64,
    nextmax_l: f64,
    nextmax_r: f64,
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
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 1002),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 1002),
            sweep_l: std::f64::consts::PI,
            sweep_r: std::f64::consts::PI,
            nextmax_l: 0.5,
            nextmax_r: 0.5,
            gcount: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_flutter, control_speed, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut flut_depth = f64::powf(f64::from(control_flutter), 4.0) * overallscale * 90.0;
        if flut_depth > 498.0 {
            flut_depth = 498.0;
        }
        let flut_frequency: f64 = 0.02 * f64::powf(f64::from(control_speed), 3.0) / overallscale;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if self.gcount < 0 || self.gcount > 999 {
                self.gcount = 999;
            }
            self.d_l[self.gcount as usize] = input_sample_l;
            let mut count: i32 = self.gcount;
            let mut offset: f64 = flut_depth + flut_depth * f64::sin(self.sweep_l);
            self.sweep_l += self.nextmax_l * flut_frequency;
            if self.sweep_l > std::f64::consts::PI * 2.0 {
                self.sweep_l -= std::f64::consts::PI * 2.0;
                self.nextmax_l = 0.24 + f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.74;
            }
            count = i32::wrapping_add(count, f64::floor(offset) as i32);
            input_sample_l = self.d_l[(count - (if count > 999 { 1000 } else { 0 })) as usize]
                * (1.0 - (offset - f64::floor(offset)));
            input_sample_l += self.d_l
                [(count + 1 - (if count + 1 > 999 { 1000 } else { 0 })) as usize]
                * (offset - f64::floor(offset));
            self.d_r[self.gcount as usize] = input_sample_r;
            count = self.gcount;
            offset = flut_depth + flut_depth * f64::sin(self.sweep_r);
            self.sweep_r += self.nextmax_r * flut_frequency;
            if self.sweep_r > std::f64::consts::PI * 2.0 {
                self.sweep_r -= std::f64::consts::PI * 2.0;
                self.nextmax_r = 0.24 + f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.74;
            }
            count = i32::wrapping_add(count, f64::floor(offset) as i32);
            input_sample_r = self.d_r[(count - (if count > 999 { 1000 } else { 0 })) as usize]
                * (1.0 - (offset - f64::floor(offset)));
            input_sample_r += self.d_r
                [(count + 1 - (if count + 1 > 999 { 1000 } else { 0 })) as usize]
                * (offset - f64::floor(offset));
            self.gcount -= 1;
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
