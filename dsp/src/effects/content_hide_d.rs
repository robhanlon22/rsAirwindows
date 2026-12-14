//! ContentHideD · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ContentHideD", "rscnid", &[]);

#[derive(Debug)]
struct State {
    demotimer: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            demotimer: 0.0,
            fpd: 123456789,
        }
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            let mut duck: f64 = 0.0;
            self.demotimer -= 1.0 / overallscale;
            if self.demotimer < 441.0 {
                duck = 1.0 - self.demotimer / 441.0;
            }
            if self.demotimer > 44100.0 {
                duck = (self.demotimer - 44100.0) / 441.0;
            }
            if duck > 1.0 {
                duck = 1.0;
            }
            duck = f64::sin((1.0 - duck) * 1.57);
            if self.demotimer < 1.0 || self.demotimer > 441000.0 {
                let randy: f64 = f64::from(self.fpd) / crate::noise::UINT_MAX;
                self.demotimer = 100000.0 * (randy + 2.0);
            }
            input_sample_l *= duck;
            input_sample_r *= duck;
            crate::noise::xorshift(&mut self.fpd);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
