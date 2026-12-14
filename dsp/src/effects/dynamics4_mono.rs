//! Dynamics4Mono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "Dynamics4Mono",
    "rsdym4",
    &[
        Parameter::new("Drive", 0.1),
        Parameter::new("Comp", 0.0),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
    ],
);

const BEZ_A: usize = 0;
const BEZ_B: usize = 1;
const BEZ_C: usize = 2;
const BEZ_CTRL: usize = 3;
const BEZ_CYCLE: usize = 4;
const BEZ_MIN: usize = 5;
const BEZ_COMP: usize = 6;
const BIP_DV_AA: usize = 0;
const BIP_DV_AB: usize = 1;
const BIP_DV_AC: usize = 2;
const BIP_DV_AD: usize = 3;
const BIP_PV_AA: usize = 4;
const BIP_PV_AB: usize = 5;
const BIP_PV_AC: usize = 6;
const BIP_PV_AD: usize = 7;
#[derive(Debug)]
struct State {
    bez_comp_: [f64; 7],
    bip: [f64; 8],
    bip_delta: f64,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            bez_comp_: [0.0; 7],
            bip: [0.0; 8],
            bip_delta: 0.0,
            fpd: 123456789,
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_drive, control_comp, control_attack, control_release] = params;
        let mut highest_sample: f64 = 0.0;
        for (&prescan_l, &_prescan_r) in left.iter().zip(right.iter()) {
            if highest_sample < f64::abs(prescan_l) {
                highest_sample = f64::abs(prescan_l);
            }
        }
        let overallscale = crate::math::scale(sample_rate);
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
        let thresh: f64 =
            f64::powf(f64::from(control_comp) + 0.6180339887498949, 2.0) * 1.618033988749895;
        let ratio = f64::powf(1.0 - f64::from(control_comp), 1.618033988749895);
        let more = f64::from(control_drive) * 10.0;
        let mut back_down: f64 = 1.0;
        if more != 0.0 {
            back_down = 1.0 / f64::sqrt(more);
        }
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = crate::noise::denormal(*left_sample, self.fpd);
            if more != 1.0 {
                input_sample_l *= more;
            }
            let dry_comp_l: f64 = input_sample_l;
            input_sample_l *= self.bez_comp_[BEZ_COMP] / thresh;
            let ctrl: f64 = f64::min(
                highest_sample * more,
                f64::sqrt(thresh) * self.bez_comp_[BEZ_COMP] * 0.6180339887498949,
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
            input_sample_l = input_sample_l * (1.0 - ratio) * self.bez_comp_[BEZ_COMP] * thresh;
            input_sample_l += dry_comp_l * ratio * (1.0 - self.bez_comp_[BEZ_COMP] * (1.0 - ratio));
            if more != 1.0 {
                input_sample_l *= more;
            }
            self.bip_delta = input_sample_l;
            input_sample_l = input_sample_l.clamp(-2.305929007734908, 2.305929007734908);
            let addtwo: f64 = input_sample_l * input_sample_l;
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
            self.bip[BIP_DV_AA] = self.bip_delta - input_sample_l;
            self.bip[BIP_DV_AB] = self.bip[BIP_PV_AA] - self.bip[BIP_DV_AA];
            self.bip[BIP_PV_AA] = self.bip[BIP_DV_AA];
            self.bip[BIP_DV_AC] = self.bip[BIP_PV_AB] - self.bip[BIP_DV_AB];
            self.bip[BIP_PV_AB] = self.bip[BIP_DV_AB];
            self.bip[BIP_DV_AD] = self.bip[BIP_PV_AC] - self.bip[BIP_DV_AC];
            self.bip[BIP_PV_AC] = self.bip[BIP_DV_AC];
            let bip_dv_e: f64 = self.bip[BIP_PV_AD] - self.bip[BIP_DV_AD];
            self.bip[BIP_PV_AD] = self.bip[BIP_DV_AD];
            input_sample_l *= 1.0
                + f64::abs(self.bip[BIP_DV_AC]) * 0.0618
                + f64::abs(self.bip[BIP_DV_AD]) * -0.05982
                + f64::abs(bip_dv_e) * 0.0206;
            if back_down != 1.0 {
                input_sample_l *= back_down;
            }

            let expon: i32 = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample_l += (f64::from(self.fpd) - 2147483647.0)
                * 3.553e-44
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
        }
    }
}
