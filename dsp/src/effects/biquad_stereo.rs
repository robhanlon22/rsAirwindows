//! BiquadStereo · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::indexed(&["Lowpass", "Highpass", "Bandpass", "Notch"]);

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BiquadStereo",
    "rsbiqs",
    &[
        Parameter::new("Type", 0.0).menu(MODES),
        Parameter::new("Freq", 0.499_950_02).linear(0.0001, 1.0),
        Parameter::new("Q", 0.023_244_414).linear(0.01, 30.0),
        Parameter::new("Inv/Dry/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    biquad: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_type_val, control_freq, control_q, control_inv_dry_wet] = params;
        let type_val = MODES.index(control_type_val) + 1;
        self.biquad[0] = f64::from(
            (9.999999747378752e-05 + f64::from(control_freq) * 0.9999000000025262) as f32,
        ) * 0.499;
        if self.biquad[0] < 0.0001 {
            self.biquad[0] = 0.0001;
        }
        self.biquad[1] =
            f64::from((0.009999999776482582 + f64::from(control_q) * 29.990000000223517) as f32);
        if self.biquad[1] < 0.0001 {
            self.biquad[1] = 0.0001;
        }
        let wet: f64 = f64::from((-1.0 + f64::from(control_inv_dry_wet) * 2.0) as f32);
        if type_val == 1 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[0]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[1] + k * k);
            self.biquad[2] = k * k * norm;
            self.biquad[3] = 2.0 * self.biquad[2];
            self.biquad[4] = self.biquad[2];
            self.biquad[5] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[6] = (1.0 - k / self.biquad[1] + k * k) * norm;
        }
        if type_val == 2 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[0]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[1] + k * k);
            self.biquad[2] = norm;
            self.biquad[3] = -2.0 * self.biquad[2];
            self.biquad[4] = self.biquad[2];
            self.biquad[5] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[6] = (1.0 - k / self.biquad[1] + k * k) * norm;
        }
        if type_val == 3 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[0]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[1] + k * k);
            self.biquad[2] = k / self.biquad[1] * norm;
            self.biquad[3] = 0.0;
            self.biquad[4] = -self.biquad[2];
            self.biquad[5] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[6] = (1.0 - k / self.biquad[1] + k * k) * norm;
        }
        if type_val == 4 {
            let k = f64::tan(std::f64::consts::PI * self.biquad[0]);
            let norm: f64 = 1.0 / (1.0 + k / self.biquad[1] + k * k);
            self.biquad[2] = (1.0 + k * k) * norm;
            self.biquad[3] = 2.0 * (k * k - 1.0) * norm;
            self.biquad[4] = self.biquad[2];
            self.biquad[5] = self.biquad[3];
            self.biquad[6] = (1.0 - k / self.biquad[1] + k * k) * norm;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            let temp_sample_l: f64 = input_sample_l * self.biquad[2] + self.biquad[7];
            self.biquad[7] =
                input_sample_l * self.biquad[3] - temp_sample_l * self.biquad[5] + self.biquad[8];
            self.biquad[8] = input_sample_l * self.biquad[4] - temp_sample_l * self.biquad[6];
            input_sample_l = temp_sample_l;
            let temp_sample_r: f64 = input_sample_r * self.biquad[2] + self.biquad[9];
            self.biquad[9] =
                input_sample_r * self.biquad[3] - temp_sample_r * self.biquad[5] + self.biquad[10];
            self.biquad[10] = input_sample_r * self.biquad[4] - temp_sample_r * self.biquad[6];
            input_sample_r = temp_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - f64::abs(wet));
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - f64::abs(wet));
            }
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            expon = crate::noise::exponent(f64::from(input_sample_r as f32));
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
