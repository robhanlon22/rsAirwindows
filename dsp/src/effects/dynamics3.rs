//! Dynamics3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dynamics3",
    "rsdyn3",
    &[
        Parameter::new("Thresh", 1.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

const BEZ_A: usize = 0;
const BEZ_B: usize = 1;
const BEZ_C: usize = 2;
const BEZ_CTRL: usize = 3;
const BEZ_CYCLE: usize = 4;
const BEZ_MIN: usize = 5;
const BEZ_COMP: usize = 6;
#[derive(Debug, Default)]
struct State {
    bez_comp_: [f64; 7],
    noise: crate::noise::Stereo,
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
        let &[control_thresh, control_attack, control_release, control_inv_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let bez_thresh: f64 =
            f64::powf(f64::from(control_thresh) + 0.6180339887498949, 2.0) * 1.618033988749895;
        let sqr_thresh = f64::sqrt(bez_thresh);
        let mut bez_rez: f64 = f64::max(
            f64::powf((1.0 - f64::from(control_attack)) * 0.4, 4.0) / overallscale,
            0.0001,
        );
        bez_rez /= 2.0 / f64::powf(overallscale, 0.5 - (overallscale - 1.0) * 0.0375);
        let mut stepped: i32 = 999999;
        if bez_rez > 1e-06 {
            stepped = (1.0 / bez_rez) as i32;
        }
        bez_rez = 0.99999999 / f64::from(stepped);
        let bez_trim: f64 = 1.0 - bez_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let mut slo_rez: f64 = f64::max(
            f64::powf((1.0 - f64::from(control_release)) * 0.4, 4.0) / overallscale,
            1e-05,
        );
        slo_rez /= 2.0 / f64::powf(overallscale, 0.5 - (overallscale - 1.0) * 0.0375);
        let inv_dry: f64 = f64::powf(
            1.0 - f64::abs(f64::from(control_inv_wet) - 0.5) * 2.0,
            1.618033988749895,
        );
        let compress: bool = f64::from(control_inv_wet) > 0.499999;
        let comp_bypass: bool = bez_thresh > 4.236;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if !comp_bypass {
                let dry_comp_l: f64 = input_sample_l;
                let dry_comp_r: f64 = input_sample_r;
                if compress {
                    input_sample_l *= self.bez_comp_[BEZ_COMP] / bez_thresh;
                    input_sample_r *= self.bez_comp_[BEZ_COMP] / bez_thresh;
                } else {
                    input_sample_l /= bez_thresh;
                    input_sample_r /= bez_thresh;
                }
                let ctrl: f64 = f64::min(
                    f64::max(f64::abs(input_sample_l), f64::abs(input_sample_r)),
                    sqr_thresh * self.bez_comp_[BEZ_COMP] * 0.6180339887498949,
                );
                self.bez_comp_[BEZ_MIN] = f64::max(self.bez_comp_[BEZ_MIN] - slo_rez, ctrl);
                self.bez_comp_[BEZ_CTRL] += self.bez_comp_[BEZ_MIN] * bez_rez;
                self.bez_comp_[BEZ_CYCLE] += bez_rez;
                if self.bez_comp_[BEZ_CYCLE] > bez_trim {
                    self.bez_comp_[BEZ_CYCLE] = 0.0;
                    self.bez_comp_[BEZ_C] = self.bez_comp_[BEZ_B];
                    self.bez_comp_[BEZ_B] = self.bez_comp_[BEZ_A];
                    self.bez_comp_[BEZ_A] = self.bez_comp_[BEZ_CTRL];
                    self.bez_comp_[BEZ_CTRL] = 0.0;
                }
                let x_: f64 = self.bez_comp_[BEZ_CYCLE];
                self.bez_comp_[BEZ_COMP] = self.bez_comp_[BEZ_B]
                    + self.bez_comp_[BEZ_C] * (1.0 - x_) * (1.0 - x_)
                    + self.bez_comp_[BEZ_B] * 2.0 * (1.0 - x_) * x_
                    + self.bez_comp_[BEZ_A] * x_ * x_;
                self.bez_comp_[BEZ_COMP] = 1.0 - f64::min(self.bez_comp_[BEZ_COMP], 0.9999);
                if compress {
                    input_sample_l =
                        input_sample_l * (1.0 - inv_dry) * self.bez_comp_[BEZ_COMP] * bez_thresh;
                    input_sample_l = input_sample_l.clamp(-2.305929007734908, 2.305929007734908);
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
                    input_sample_l +=
                        dry_comp_l * inv_dry * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - inv_dry));
                    input_sample_r =
                        input_sample_r * (1.0 - inv_dry) * self.bez_comp_[BEZ_COMP] * bez_thresh;
                    input_sample_r = input_sample_r.clamp(-2.305929007734908, 2.305929007734908);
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
                    input_sample_r +=
                        dry_comp_r * inv_dry * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - inv_dry));
                } else {
                    input_sample_l = input_sample_l / (0.1 + bez_thresh) * (1.0 - inv_dry)
                        / self.bez_comp_[BEZ_COMP];
                    input_sample_l = input_sample_l.clamp(-2.305929007734908, 2.305929007734908);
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
                    input_sample_l +=
                        dry_comp_l * inv_dry * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - inv_dry));
                    input_sample_r = input_sample_r / (0.1 + bez_thresh) * (1.0 - inv_dry)
                        / self.bez_comp_[BEZ_COMP];
                    input_sample_r = input_sample_r.clamp(-2.305929007734908, 2.305929007734908);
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
                    input_sample_r +=
                        dry_comp_r * inv_dry * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - inv_dry));
                }
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
