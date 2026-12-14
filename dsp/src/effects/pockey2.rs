//! Pockey2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pockey2",
    "rspocl",
    &[
        Parameter::new("DeFreq", 0.0),
        Parameter::new("DeRez", 0.66).linear(4.0, 16.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    held_sample_l: f64,
    previous_held_l: f64,
    last_sample_r: f64,
    held_sample_r: f64,
    previous_held_r: f64,
    position: f64,
    noise: crate::noise::Stereo,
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
        let &[control_de_freq, control_de_rez, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let freq: i32 =
            f64::floor(f64::powf(f64::from(control_de_freq), 3.0) * 32.0 * overallscale) as i32;
        let rez: f64 = 4.0 + f64::from(control_de_rez) * 12.0;
        let rez_factor: i32 = f64::powf(2.0, rez) as i32;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            if input_sample_l > 0.0 {
                input_sample_l = f64::ln(1.0 + 255.0 * f64::abs(input_sample_l)) / f64::ln(255.0);
            }
            if input_sample_l < 0.0 {
                input_sample_l = -f64::ln(1.0 + 255.0 * f64::abs(input_sample_l)) / f64::ln(255.0);
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if input_sample_r > 0.0 {
                input_sample_r = f64::ln(1.0 + 255.0 * f64::abs(input_sample_r)) / f64::ln(255.0);
            }
            if input_sample_r < 0.0 {
                input_sample_r = -f64::ln(1.0 + 255.0 * f64::abs(input_sample_r)) / f64::ln(255.0);
            }
            input_sample_l *= f64::from(rez_factor);
            input_sample_r *= f64::from(rez_factor);
            if input_sample_l > 0.0 {
                input_sample_l = f64::floor(input_sample_l);
            }
            if input_sample_l < 0.0 {
                input_sample_l = -f64::floor(-input_sample_l);
            }
            if input_sample_r > 0.0 {
                input_sample_r = f64::floor(input_sample_r);
            }
            if input_sample_r < 0.0 {
                input_sample_r = -f64::floor(-input_sample_r);
            }
            input_sample_l /= f64::from(rez_factor);
            input_sample_r /= f64::from(rez_factor);
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            if input_sample_l > 0.0 {
                input_sample_l = (f64::powf(256.0, f64::abs(input_sample_l)) - 1.0) / 255.0;
            }
            if input_sample_l < 0.0 {
                input_sample_l = -(f64::powf(256.0, f64::abs(input_sample_l)) - 1.0) / 255.0;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if input_sample_r > 0.0 {
                input_sample_r = (f64::powf(256.0, f64::abs(input_sample_r)) - 1.0) / 255.0;
            }
            if input_sample_r < 0.0 {
                input_sample_r = -(f64::powf(256.0, f64::abs(input_sample_r)) - 1.0) / 255.0;
            }
            let mut blur_l: f64 =
                0.6180339887498949 - f64::abs(input_sample_l - self.last_sample_l) * overallscale;
            if blur_l < 0.0 {
                blur_l = 0.0;
            }
            let mut blur_r: f64 =
                0.6180339887498949 - f64::abs(input_sample_r - self.last_sample_r) * overallscale;
            if blur_r < 0.0 {
                blur_r = 0.0;
            }
            if self.position < 1.0 {
                self.position = f64::from(freq);
                self.held_sample_l = input_sample_l;
                self.held_sample_r = input_sample_r;
            }
            input_sample_l = self.held_sample_l;
            input_sample_r = self.held_sample_r;
            self.last_sample_l = dry_sample_l;
            self.last_sample_r = dry_sample_r;
            self.position -= 1.0;
            input_sample_l = input_sample_l * blur_l + self.previous_held_l * (1.0 - blur_l);
            input_sample_r = input_sample_r * blur_r + self.previous_held_r * (1.0 - blur_r);
            self.previous_held_l = self.held_sample_l;
            self.previous_held_r = self.held_sample_r;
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
