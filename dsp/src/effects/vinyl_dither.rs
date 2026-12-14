//! VinylDither · Airwindows (MIT)
use crate::{noise::RESOLUTIONS, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "VinylDither",
    "rsvdth",
    &[
        Parameter::new("Quant", 1.0).menu(RESOLUTIONS),
        Parameter::new("DeRez", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    ns_odd_l: f64,
    prev_l: f64,
    ns_l: [f64; 16],
    ns_odd_r: f64,
    prev_r: f64,
    ns_r: [f64; 16],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            ns_odd_l: 0.0,
            prev_l: 0.0,
            ns_l: [0.0; 16],
            ns_odd_r: 0.0,
            prev_r: 0.0,
            ns_r: [0.0; 16],
            noise: crate::noise::Stereo::default(),
        };
        state.ns_l[0] = 0.0;
        state.ns_l[1] = 0.0;
        state.ns_l[2] = 0.0;
        state.ns_l[3] = 0.0;
        state.ns_l[4] = 0.0;
        state.ns_l[5] = 0.0;
        state.ns_l[6] = 0.0;
        state.ns_l[7] = 0.0;
        state.ns_l[8] = 0.0;
        state.ns_l[9] = 0.0;
        state.ns_l[10] = 0.0;
        state.ns_l[11] = 0.0;
        state.ns_l[12] = 0.0;
        state.ns_l[13] = 0.0;
        state.ns_l[14] = 0.0;
        state.ns_l[15] = 0.0;
        state.ns_r[0] = 0.0;
        state.ns_r[1] = 0.0;
        state.ns_r[2] = 0.0;
        state.ns_r[3] = 0.0;
        state.ns_r[4] = 0.0;
        state.ns_r[5] = 0.0;
        state.ns_r[6] = 0.0;
        state.ns_r[7] = 0.0;
        state.ns_r[8] = 0.0;
        state.ns_r[9] = 0.0;
        state.ns_r[10] = 0.0;
        state.ns_r[11] = 0.0;
        state.ns_r[12] = 0.0;
        state.ns_r[13] = 0.0;
        state.ns_r[14] = 0.0;
        state.ns_r[15] = 0.0;
        state
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_quant, control_de_rez] = params;
        let mut abs_sample: f64;
        let mut scale_factor = if RESOLUTIONS.index(control_quant) == 1 {
            8_388_608.0_f32
        } else {
            32_768.0_f32
        };
        let derez: f32 = control_de_rez;
        if f64::from(derez) > 0.0 {
            scale_factor =
                (f64::from(scale_factor) * (f64::powf(1.0 - f64::from(derez), 6.0))) as f32;
        }
        if f64::from(scale_factor) < 0.0001 {
            scale_factor = 0.0001f32;
        }
        let mut out_scale: f32 = scale_factor;
        if f64::from(out_scale) < 8.0 {
            out_scale = 8.0f32;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l *= f64::from(scale_factor);
            input_sample_r *= f64::from(scale_factor);
            abs_sample = f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[0] += abs_sample;
            self.ns_l[0] /= 2.0;
            abs_sample -= self.ns_l[0];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[1] += abs_sample;
            self.ns_l[1] /= 2.0;
            abs_sample -= self.ns_l[1];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[2] += abs_sample;
            self.ns_l[2] /= 2.0;
            abs_sample -= self.ns_l[2];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[3] += abs_sample;
            self.ns_l[3] /= 2.0;
            abs_sample -= self.ns_l[3];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[4] += abs_sample;
            self.ns_l[4] /= 2.0;
            abs_sample -= self.ns_l[4];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[5] += abs_sample;
            self.ns_l[5] /= 2.0;
            abs_sample -= self.ns_l[5];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[6] += abs_sample;
            self.ns_l[6] /= 2.0;
            abs_sample -= self.ns_l[6];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[7] += abs_sample;
            self.ns_l[7] /= 2.0;
            abs_sample -= self.ns_l[7];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[8] += abs_sample;
            self.ns_l[8] /= 2.0;
            abs_sample -= self.ns_l[8];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[9] += abs_sample;
            self.ns_l[9] /= 2.0;
            abs_sample -= self.ns_l[9];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[10] += abs_sample;
            self.ns_l[10] /= 2.0;
            abs_sample -= self.ns_l[10];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[11] += abs_sample;
            self.ns_l[11] /= 2.0;
            abs_sample -= self.ns_l[11];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[12] += abs_sample;
            self.ns_l[12] /= 2.0;
            abs_sample -= self.ns_l[12];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[13] += abs_sample;
            self.ns_l[13] /= 2.0;
            abs_sample -= self.ns_l[13];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[14] += abs_sample;
            self.ns_l[14] /= 2.0;
            abs_sample -= self.ns_l[14];
            crate::noise::xorshift(&mut self.noise.left);
            abs_sample += f64::from(self.noise.left) / crate::noise::UINT_MAX - 0.5;
            self.ns_l[15] += abs_sample;
            self.ns_l[15] /= 2.0;
            abs_sample -= self.ns_l[15];
            abs_sample += input_sample_l;
            if self.ns_odd_l > 0.0 {
                self.ns_odd_l -= 0.97;
            }
            if self.ns_odd_l < 0.0 {
                self.ns_odd_l += 0.97;
            }
            self.ns_odd_l -= self.ns_odd_l * self.ns_odd_l * self.ns_odd_l * 0.475;
            self.ns_odd_l += self.prev_l;
            abs_sample += self.ns_odd_l * 0.475;
            self.prev_l = f64::floor(abs_sample) - input_sample_l;
            input_sample_l = f64::floor(abs_sample);
            abs_sample = f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[0] += abs_sample;
            self.ns_r[0] /= 2.0;
            abs_sample -= self.ns_r[0];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[1] += abs_sample;
            self.ns_r[1] /= 2.0;
            abs_sample -= self.ns_r[1];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[2] += abs_sample;
            self.ns_r[2] /= 2.0;
            abs_sample -= self.ns_r[2];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[3] += abs_sample;
            self.ns_r[3] /= 2.0;
            abs_sample -= self.ns_r[3];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[4] += abs_sample;
            self.ns_r[4] /= 2.0;
            abs_sample -= self.ns_r[4];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[5] += abs_sample;
            self.ns_r[5] /= 2.0;
            abs_sample -= self.ns_r[5];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[6] += abs_sample;
            self.ns_r[6] /= 2.0;
            abs_sample -= self.ns_r[6];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[7] += abs_sample;
            self.ns_r[7] /= 2.0;
            abs_sample -= self.ns_r[7];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[8] += abs_sample;
            self.ns_r[8] /= 2.0;
            abs_sample -= self.ns_r[8];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[9] += abs_sample;
            self.ns_r[9] /= 2.0;
            abs_sample -= self.ns_r[9];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[10] += abs_sample;
            self.ns_r[10] /= 2.0;
            abs_sample -= self.ns_r[10];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[11] += abs_sample;
            self.ns_r[11] /= 2.0;
            abs_sample -= self.ns_r[11];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[12] += abs_sample;
            self.ns_r[12] /= 2.0;
            abs_sample -= self.ns_r[12];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[13] += abs_sample;
            self.ns_r[13] /= 2.0;
            abs_sample -= self.ns_r[13];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[14] += abs_sample;
            self.ns_r[14] /= 2.0;
            abs_sample -= self.ns_r[14];
            crate::noise::xorshift(&mut self.noise.right);
            abs_sample += f64::from(self.noise.right) / crate::noise::UINT_MAX - 0.5;
            self.ns_r[15] += abs_sample;
            self.ns_r[15] /= 2.0;
            abs_sample -= self.ns_r[15];
            abs_sample += input_sample_r;
            if self.ns_odd_r > 0.0 {
                self.ns_odd_r -= 0.97;
            }
            if self.ns_odd_r < 0.0 {
                self.ns_odd_r += 0.97;
            }
            self.ns_odd_r -= self.ns_odd_r * self.ns_odd_r * self.ns_odd_r * 0.475;
            self.ns_odd_r += self.prev_r;
            abs_sample += self.ns_odd_r * 0.475;
            self.prev_r = f64::floor(abs_sample) - input_sample_r;
            input_sample_r = f64::floor(abs_sample);
            input_sample_l /= f64::from(out_scale);
            input_sample_r /= f64::from(out_scale);
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
