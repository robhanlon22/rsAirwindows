//! Discontapeity · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Discontapeity", "rsdctp", &[Parameter::new("More", 0.0)]);

const DSC_BUF: i32 = 256;
#[derive(Debug)]
struct State {
    d_ba_l: Box<[f64]>,
    d_ba_pos_l: f64,
    d_ba_xl: i32,
    d_ba_r: Box<[f64]>,
    d_ba_pos_r: f64,
    d_ba_xr: i32,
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
            d_ba_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_ba_l), 0.0, 261),
            d_ba_pos_l: 0.0,
            d_ba_xl: 1,
            d_ba_r: crate::buffer(old.map(|s| &mut s.d_ba_r), 0.0, 261),
            d_ba_pos_r: 0.0,
            d_ba_xr: 1,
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
        let &[control_more] = params;
        let overallscale = crate::math::scale(sample_rate);
        let more_discontinuity: f64 = f64::max(
            f64::powf(f64::from(control_more) * 0.42, 3.0) * overallscale,
            1e-05,
        );
        let more_tape_hack = f64::from(control_more) * 1.4152481 + 1.2;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= more_discontinuity;
            self.d_ba_l[self.d_ba_xl as usize] = input_sample_l;
            self.d_ba_pos_l *= 0.5;
            self.d_ba_pos_l += f64::abs(input_sample_l * (input_sample_l * 0.25 - 0.5) * 0.5);
            self.d_ba_pos_l = f64::min(self.d_ba_pos_l, 1.0);
            let mut d_bdly: i32 = f64::floor(self.d_ba_pos_l * f64::from(DSC_BUF)) as i32;
            let mut d_bi: f64 = self.d_ba_pos_l * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_l =
                self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_l +=
                self.d_ba_l[(self.d_ba_xl - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_ba_xl += 1;
            if self.d_ba_xl < 0 || self.d_ba_xl >= DSC_BUF {
                self.d_ba_xl = 0;
            }
            input_sample_l /= more_discontinuity;
            input_sample_l =
                (input_sample_l * more_tape_hack).clamp(-2.305929007734908, 2.305929007734908);
            let mut addtwo: f64 = input_sample_l * input_sample_l;
            let mut empower: f64 = input_sample_l * addtwo;
            input_sample_l -= empower / 6.0;
            empower *= addtwo;
            input_sample_l += empower / 69.0;
            empower *= addtwo;
            input_sample_l -= empower / 2530.08;
            empower *= addtwo;
            input_sample_l += empower / 224985.6;
            empower *= addtwo;
            input_sample_l -= empower / f64::from(9979200.0f32);
            input_sample_l *= 0.9239;
            input_sample_r *= more_discontinuity;
            self.d_ba_r[self.d_ba_xr as usize] = input_sample_r;
            self.d_ba_pos_r *= 0.5;
            self.d_ba_pos_r += f64::abs(input_sample_r * (input_sample_r * 0.25 - 0.5) * 0.5);
            self.d_ba_pos_r = f64::min(self.d_ba_pos_r, 1.0);
            d_bdly = f64::floor(self.d_ba_pos_r * f64::from(DSC_BUF)) as i32;
            d_bi = self.d_ba_pos_r * f64::from(DSC_BUF) - f64::from(d_bdly);
            input_sample_r =
                self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * (1.0 - d_bi);
            d_bdly += 1;
            input_sample_r +=
                self.d_ba_r[(self.d_ba_xr - d_bdly).rem_euclid(DSC_BUF) as usize] * d_bi;
            self.d_ba_xr += 1;
            if self.d_ba_xr < 0 || self.d_ba_xr >= DSC_BUF {
                self.d_ba_xr = 0;
            }
            input_sample_r /= more_discontinuity;
            input_sample_r =
                (input_sample_r * more_tape_hack).clamp(-2.305929007734908, 2.305929007734908);
            addtwo = input_sample_r * input_sample_r;
            empower = input_sample_r * addtwo;
            input_sample_r -= empower / 6.0;
            empower *= addtwo;
            input_sample_r += empower / 69.0;
            empower *= addtwo;
            input_sample_r -= empower / 2530.08;
            empower *= addtwo;
            input_sample_r += empower / 224985.6;
            empower *= addtwo;
            input_sample_r -= empower / f64::from(9979200.0f32);
            input_sample_r *= 0.9239;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
