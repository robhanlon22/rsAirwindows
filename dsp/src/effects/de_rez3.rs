//! DeRez3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeRez3",
    "rsdrzz",
    &[
        Parameter::new("Rate", 1.0),
        Parameter::new("Rez", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_BL: usize = 1;
const BEZ_CL: usize = 2;
const BEZ_SAMP_L: usize = 5;
const BEZ_AR: usize = 6;
const BEZ_BR: usize = 7;
const BEZ_CR: usize = 8;
const BEZ_SAMP_R: usize = 11;
const BEZ_CYCLE: usize = 12;
#[derive(Debug)]
struct State {
    rez_a: f64,
    rez_b: f64,
    bit_a: f64,
    bit_b: f64,
    wet_a: f64,
    wet_b: f64,
    bez: [f64; 13],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            rez_a: 1.0,
            rez_b: 1.0,
            bit_a: 1.0,
            bit_b: 1.0,
            wet_a: 1.0,
            wet_b: 1.0,
            bez: [0.0; 13],
            noise: crate::noise::Stereo::default(),
        };
        state.bez[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_rate_val, control_rez, control_dry_wet] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.rez_a = self.rez_b;
        self.rez_b = f64::powf(f64::from(control_rate_val), 3.0) / overallscale;
        self.bit_a = self.bit_b;
        self.bit_b = f64::from(control_rez) * 15.0 + 1.0;
        self.wet_a = self.wet_b;
        self.wet_b = f64::from(control_dry_wet) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let mut rez: f64 = self.rez_a * temp + self.rez_b * (1.0 - temp);
            let bit: f64 = self.bit_a * temp + self.bit_b * (1.0 - temp);
            let mut wet: f64 = self.wet_a * temp + self.wet_b * (1.0 - temp);
            if rez < 0.0005 {
                rez = 0.0005;
            }
            let bit_factor = f64::powf(2.0, bit);
            let mut dry: f64 = 2.0 - wet;
            wet = wet.clamp(0.0, 1.0);
            dry = dry.clamp(0.0, 1.0);
            input_sample_l *= bit_factor;
            input_sample_l = f64::floor(input_sample_l + 0.5 / bit_factor);
            input_sample_l /= bit_factor;
            input_sample_r *= bit_factor;
            input_sample_r = f64::floor(input_sample_r + 0.5 / bit_factor);
            input_sample_r /= bit_factor;
            self.bez[BEZ_CYCLE] += rez;
            self.bez[BEZ_SAMP_L] += input_sample_l * rez;
            self.bez[BEZ_SAMP_R] += input_sample_r * rez;
            if self.bez[BEZ_CYCLE] > 1.0 {
                self.bez[BEZ_CYCLE] -= 1.0;
                self.bez[BEZ_CL] = self.bez[BEZ_BL];
                self.bez[BEZ_BL] = self.bez[BEZ_AL];
                self.bez[BEZ_AL] = input_sample_l;
                self.bez[BEZ_SAMP_L] = 0.0;
                self.bez[BEZ_CR] = self.bez[BEZ_BR];
                self.bez[BEZ_BR] = self.bez[BEZ_AR];
                self.bez[BEZ_AR] = input_sample_r;
                self.bez[BEZ_SAMP_R] = 0.0;
            }
            let cbl: f64 = self.bez[BEZ_CL] * (1.0 - self.bez[BEZ_CYCLE])
                + self.bez[BEZ_BL] * self.bez[BEZ_CYCLE];
            let cbr: f64 = self.bez[BEZ_CR] * (1.0 - self.bez[BEZ_CYCLE])
                + self.bez[BEZ_BR] * self.bez[BEZ_CYCLE];
            let bal: f64 = self.bez[BEZ_BL] * (1.0 - self.bez[BEZ_CYCLE])
                + self.bez[BEZ_AL] * self.bez[BEZ_CYCLE];
            let bar: f64 = self.bez[BEZ_BR] * (1.0 - self.bez[BEZ_CYCLE])
                + self.bez[BEZ_AR] * self.bez[BEZ_CYCLE];
            let cbal: f64 =
                (self.bez[BEZ_BL] + cbl * (1.0 - self.bez[BEZ_CYCLE]) + bal * self.bez[BEZ_CYCLE])
                    * 0.5;
            let cbar: f64 =
                (self.bez[BEZ_BR] + cbr * (1.0 - self.bez[BEZ_CYCLE]) + bar * self.bez[BEZ_CYCLE])
                    * 0.5;
            input_sample_l = wet * cbal + dry * dry_sample_l;
            input_sample_r = wet * cbar + dry * dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
