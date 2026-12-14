//! Elliptical · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Elliptical",
    "rselli",
    &[Parameter::new("Cutoff", 0.5), Parameter::new("Slope", 0.5)],
);

#[derive(Debug)]
struct State {
    iir_a: f64,
    iir_b: f64,
    iir_c: f64,
    iir_d: f64,
    iir_e: f64,
    iir_f: f64,
    iir_g: f64,
    iir_h: f64,
    fp_flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_a: 0.0,
            iir_b: 0.0,
            iir_c: 0.0,
            iir_d: 0.0,
            iir_e: 0.0,
            iir_f: 0.0,
            iir_g: 0.0,
            iir_h: 0.0,
            fp_flip: true,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_cutoff, control_slope] = params;
        let overallscale = crate::math::scale(sample_rate);
        let rangescale: f64 = 0.1 / overallscale;
        let mut cutoff = f64::powf(f64::from(control_cutoff), 3.0);
        let mut slope = f64::powf(f64::from(control_slope), 3.0) * 6.0;
        let new_a: f64 = cutoff * rangescale;
        let new_b: f64 = new_a;
        let fp_old: f64 = 0.6180339887498949;
        let new_c: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * (1.0 - fp_old);
        let new_d: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * (1.0 - fp_old);
        let new_e: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * (1.0 - fp_old);
        let new_f: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * (1.0 - fp_old);
        let new_g: f64 = cutoff * rangescale;
        cutoff = cutoff * fp_old + 1e-05 * (1.0 - fp_old);
        let new_h: f64 = cutoff * rangescale;
        let mut poles_c: f64 = slope;
        if slope > 1.0 {
            poles_c = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        let mut poles_d: f64 = slope;
        if slope > 1.0 {
            poles_d = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        let mut poles_e: f64 = slope;
        if slope > 1.0 {
            poles_e = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        let mut poles_f: f64 = slope;
        if slope > 1.0 {
            poles_f = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        let mut poles_g: f64 = slope;
        if slope > 1.0 {
            poles_g = 1.0;
        }
        slope -= 1.0;
        if slope < 0.0 {
            slope = 0.0;
        }
        let mut poles_h: f64 = slope;
        if slope > 1.0 {
            poles_h = 1.0;
        }

        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mid: f64 = input_sample_l + input_sample_r;
            let mut side: f64 = input_sample_l - input_sample_r;
            let mut temp: f64 = side;
            let mut correction: f64;
            if self.fp_flip {
                self.iir_a = self.iir_a * (1.0 - new_a) + temp * new_a;
                temp -= self.iir_a;
                correction = self.iir_a;
            } else {
                self.iir_b = self.iir_b * (1.0 - new_b) + temp * new_b;
                temp -= self.iir_b;
                correction = self.iir_b;
            }
            self.iir_c = self.iir_c * (1.0 - new_c) + temp * new_c;
            temp -= self.iir_c;
            self.iir_d = self.iir_d * (1.0 - new_d) + temp * new_d;
            temp -= self.iir_d;
            self.iir_e = self.iir_e * (1.0 - new_e) + temp * new_e;
            temp -= self.iir_e;
            self.iir_f = self.iir_f * (1.0 - new_f) + temp * new_f;
            temp -= self.iir_f;
            self.iir_g = self.iir_g * (1.0 - new_g) + temp * new_g;
            temp -= self.iir_g;
            self.iir_h = self.iir_h * (1.0 - new_h) + temp * new_h;

            if poles_c == 1.0 {
                correction += self.iir_c;
            }
            if poles_c > 0.0 && poles_c < 1.0 {
                correction += self.iir_c * poles_c;
            }
            if poles_d == 1.0 {
                correction += self.iir_d;
            }
            if poles_d > 0.0 && poles_d < 1.0 {
                correction += self.iir_d * poles_d;
            }
            if poles_e == 1.0 {
                correction += self.iir_e;
            }
            if poles_e > 0.0 && poles_e < 1.0 {
                correction += self.iir_e * poles_e;
            }
            if poles_f == 1.0 {
                correction += self.iir_f;
            }
            if poles_f > 0.0 && poles_f < 1.0 {
                correction += self.iir_f * poles_f;
            }
            if poles_g == 1.0 {
                correction += self.iir_g;
            }
            if poles_g > 0.0 && poles_g < 1.0 {
                correction += self.iir_g * poles_g;
            }
            if poles_h == 1.0 {
                correction += self.iir_h;
            }
            if poles_h > 0.0 && poles_h < 1.0 {
                correction += self.iir_h * poles_h;
            }
            side -= correction;
            self.fp_flip = !self.fp_flip;
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
