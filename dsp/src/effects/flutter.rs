//! Flutter · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Flutter", "rsflut", &[Parameter::new("Flutter", 0.0)]);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    gcount: i32,
    rateof: f64,
    sweep: f64,
    nextmax: f64,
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
            gcount: 0,
            rateof: 0.5,
            sweep: std::f64::consts::PI,
            nextmax: 0.5,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_flutter] = params;
        let overallscale = crate::math::scale(sample_rate);
        let depth = f64::powf(f64::from(control_flutter), 2.0) * overallscale * 70.0;
        let fluttertrim: f64 = 0.0024 * f64::powf(f64::from(control_flutter), 2.0) / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.gcount < 0 || self.gcount > 999 {
                self.gcount = 999;
            }
            self.d_l[self.gcount as usize] = input_sample_l;
            self.d_r[self.gcount as usize] = input_sample_r;
            let mut count: i32 = self.gcount;
            let offset: f64 = depth + depth * f64::powf(self.rateof, 2.0) * f64::sin(self.sweep);
            count = i32::wrapping_add(count, f64::floor(offset) as i32);
            input_sample_l = self.d_l[(count - (if count > 999 { 1000 } else { 0 })) as usize]
                * (1.0 - (offset - f64::floor(offset)));
            input_sample_l += self.d_l
                [(count + 1 - (if count + 1 > 999 { 1000 } else { 0 })) as usize]
                * (offset - f64::floor(offset));
            input_sample_r = self.d_r[(count - (if count > 999 { 1000 } else { 0 })) as usize]
                * (1.0 - (offset - f64::floor(offset)));
            input_sample_r += self.d_r
                [(count + 1 - (if count + 1 > 999 { 1000 } else { 0 })) as usize]
                * (offset - f64::floor(offset));
            self.rateof = self.rateof * (1.0 - fluttertrim) + self.nextmax * fluttertrim;
            self.sweep += self.rateof * fluttertrim;
            if self.sweep >= std::f64::consts::PI * 2.0 {
                self.sweep -= std::f64::consts::PI;
                self.nextmax = 0.24 + f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.74;
            }
            self.gcount -= 1;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
