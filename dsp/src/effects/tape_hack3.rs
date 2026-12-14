//! TapeHack3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeHack3",
    "rstha3",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const BEZIER_INPUT_A: usize = 0;
const BEZIER_INPUT_B: usize = 1;
const BEZIER_INPUT_C: usize = 2;
const BEZIER_INPUT_OUT: usize = 3;
const BEZIER_OUTPUT_A: usize = 4;
const BEZIER_OUTPUT_B: usize = 5;
const BEZIER_OUTPUT_C: usize = 6;
const BEZIER_OUTPUT_OUT: usize = 7;
const BEZIER_WET_A: usize = 8;
const BEZIER_WET_B: usize = 9;
const BEZIER_WET_C: usize = 10;
const BEZIER_WET_OUT: usize = 11;
const BEZIER_CYCLE: usize = 12;
const BIP_DV_LA: usize = 0;
const BIP_DV_LB: usize = 1;
const BIP_DV_LC: usize = 2;
const BIP_DV_LD: usize = 3;
const BIP_PV_LA: usize = 4;
const BIP_PV_LB: usize = 5;
const BIP_PV_LC: usize = 6;
const BIP_PV_LD: usize = 7;
const BIP_DV_RA: usize = 8;
const BIP_DV_RB: usize = 9;
const BIP_DV_RC: usize = 10;
const BIP_DV_RD: usize = 11;
const BIP_PV_RA: usize = 12;
const BIP_PV_RB: usize = 13;
const BIP_PV_RC: usize = 14;
const BIP_PV_RD: usize = 15;
#[derive(Debug, Default)]
struct State {
    bezier: [f64; 13],
    bip: [f64; 16],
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
        let &[control_input, control_output, control_smooth, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let input = f64::from(control_input) * 10.0;
        let output = f64::from(control_output) * 0.9239;
        let mut bezier_rez: f64 = f64::max(
            f64::powf((1.0 - f64::from(control_smooth)) * 0.25, 3.0) / overallscale,
            1e-05,
        );
        let mut stepped: i32 = 999999;
        if bezier_rez > 1e-06 {
            stepped = (1.0 / bezier_rez) as i32;
        }
        bezier_rez = 0.99999999 / f64::from(stepped);
        let bezier_trim: f64 = 1.0 - bezier_rez * (f64::from(stepped) / (f64::from(stepped) + 1.0));
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.bezier[BEZIER_CYCLE] += bezier_rez;
            if self.bezier[BEZIER_CYCLE] > bezier_trim {
                self.bezier[BEZIER_CYCLE] = 0.0;
                self.bezier[BEZIER_INPUT_C] = self.bezier[BEZIER_INPUT_B];
                self.bezier[BEZIER_INPUT_B] = self.bezier[BEZIER_INPUT_A];
                self.bezier[BEZIER_OUTPUT_C] = self.bezier[BEZIER_OUTPUT_B];
                self.bezier[BEZIER_OUTPUT_B] = self.bezier[BEZIER_OUTPUT_A];
                self.bezier[BEZIER_WET_C] = self.bezier[BEZIER_WET_B];
                self.bezier[BEZIER_WET_B] = self.bezier[BEZIER_WET_A];
                self.bezier[BEZIER_INPUT_A] = input;
                self.bezier[BEZIER_OUTPUT_A] = output;
                self.bezier[BEZIER_WET_A] = wet;
            }
            let lerp: f64 = self.bezier[BEZIER_CYCLE];
            self.bezier[BEZIER_INPUT_OUT] = (self.bezier[BEZIER_INPUT_B]
                + self.bezier[BEZIER_INPUT_C] * (1.0 - lerp) * (1.0 - lerp)
                + self.bezier[BEZIER_INPUT_B] * 2.0 * (1.0 - lerp) * lerp
                + self.bezier[BEZIER_INPUT_A] * lerp * lerp)
                * 0.5;
            self.bezier[BEZIER_OUTPUT_OUT] = (self.bezier[BEZIER_OUTPUT_B]
                + self.bezier[BEZIER_OUTPUT_C] * (1.0 - lerp) * (1.0 - lerp)
                + self.bezier[BEZIER_OUTPUT_B] * 2.0 * (1.0 - lerp) * lerp
                + self.bezier[BEZIER_OUTPUT_A] * lerp * lerp)
                * 0.5;
            self.bezier[BEZIER_WET_OUT] = (self.bezier[BEZIER_WET_B]
                + self.bezier[BEZIER_WET_C] * (1.0 - lerp) * (1.0 - lerp)
                + self.bezier[BEZIER_WET_B] * 2.0 * (1.0 - lerp) * lerp
                + self.bezier[BEZIER_WET_A] * lerp * lerp)
                * 0.5;
            input_sample_l *= self.bezier[BEZIER_INPUT_OUT];
            let mut bip_delta: f64 = input_sample_l;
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
            self.bip[BIP_DV_LA] = bip_delta - input_sample_l;
            self.bip[BIP_DV_LB] = self.bip[BIP_PV_LA] - self.bip[BIP_DV_LA];
            self.bip[BIP_PV_LA] = self.bip[BIP_DV_LA];
            self.bip[BIP_DV_LC] = self.bip[BIP_PV_LB] - self.bip[BIP_DV_LB];
            self.bip[BIP_PV_LB] = self.bip[BIP_DV_LB];
            self.bip[BIP_DV_LD] = self.bip[BIP_PV_LC] - self.bip[BIP_DV_LC];
            self.bip[BIP_PV_LC] = self.bip[BIP_DV_LC];
            let mut bip_dv_e: f64 = self.bip[BIP_PV_LD] - self.bip[BIP_DV_LD];
            self.bip[BIP_PV_LD] = self.bip[BIP_DV_LD];
            input_sample_l *= 1.0
                + f64::abs(self.bip[BIP_DV_LC]) * 0.0618
                + f64::abs(self.bip[BIP_DV_LD]) * -0.05982
                + f64::abs(bip_dv_e) * 0.0206;
            input_sample_l =
                input_sample_l * self.bezier[BEZIER_OUTPUT_OUT] * self.bezier[BEZIER_WET_OUT]
                    + dry_sample_l * (1.0 - self.bezier[BEZIER_WET_OUT]);
            input_sample_r *= self.bezier[BEZIER_INPUT_OUT];
            bip_delta = input_sample_r;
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
            self.bip[BIP_DV_RA] = bip_delta - input_sample_r;
            self.bip[BIP_DV_RB] = self.bip[BIP_PV_RA] - self.bip[BIP_DV_RA];
            self.bip[BIP_PV_RA] = self.bip[BIP_DV_RA];
            self.bip[BIP_DV_RC] = self.bip[BIP_PV_RB] - self.bip[BIP_DV_RB];
            self.bip[BIP_PV_RB] = self.bip[BIP_DV_RB];
            self.bip[BIP_DV_RD] = self.bip[BIP_PV_RC] - self.bip[BIP_DV_RC];
            self.bip[BIP_PV_RC] = self.bip[BIP_DV_RC];
            bip_dv_e = self.bip[BIP_PV_RD] - self.bip[BIP_DV_RD];
            self.bip[BIP_PV_RD] = self.bip[BIP_DV_RD];
            input_sample_r *= 1.0
                + f64::abs(self.bip[BIP_DV_RC]) * 0.0618
                + f64::abs(self.bip[BIP_DV_RD]) * -0.05982
                + f64::abs(bip_dv_e) * 0.0206;
            input_sample_r =
                input_sample_r * self.bezier[BEZIER_OUTPUT_OUT] * self.bezier[BEZIER_WET_OUT]
                    + dry_sample_r * (1.0 - self.bezier[BEZIER_WET_OUT]);
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
