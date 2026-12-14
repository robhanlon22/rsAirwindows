//! DubPlate · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("DubPlate", "rsdplt", &[]);

#[derive(Debug)]
struct State {
    iir_a: f64,
    iir_b: f64,
    iir_c: f64,
    iir_d: f64,
    fp_flip: bool,
    last_sinew_al: f64,
    last_sinew_ar: f64,
    last_sinew_bl: f64,
    last_sinew_br: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_a: 0.0,
            iir_b: 0.0,
            iir_c: 0.0,
            iir_d: 0.0,
            fp_flip: true,
            last_sinew_al: 0.0,
            last_sinew_ar: 0.0,
            last_sinew_bl: 0.0,
            last_sinew_br: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let rangescale: f64 = 0.1 / overallscale;
        let iir_side: f64 = 0.287496 * rangescale;
        let iir_mid: f64 = 0.20123 * rangescale;
        let thresh_sinew_a: f64 = 0.15 / overallscale;
        let thresh_sinew_b: f64 = 0.127 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut mid: f64 = input_sample_l + input_sample_r;
            let mut side: f64 = input_sample_l - input_sample_r;
            let mut temp: f64 = side;
            let mut correction: f64;
            if self.fp_flip {
                self.iir_a = self.iir_a * (1.0 - iir_side) + temp * iir_side;
                temp -= self.iir_a;
                correction = self.iir_a;
            } else {
                self.iir_b = self.iir_b * (1.0 - iir_side) + temp * iir_side;
                temp -= self.iir_b;
                correction = self.iir_b;
            }
            self.iir_c = self.iir_c * (1.0 - iir_side) + temp * iir_side;

            correction += self.iir_c * 0.162;
            side -= f64::sin(correction);
            self.fp_flip = !self.fp_flip;
            self.iir_d = self.iir_d * (1.0 - iir_mid) + mid * iir_mid;
            mid -= f64::sin(self.iir_d);
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            temp = input_sample_l;
            let mut sinew: f64 = thresh_sinew_a * f64::cos(self.last_sinew_al * self.last_sinew_al);
            if input_sample_l - self.last_sinew_al > sinew {
                temp = self.last_sinew_al + sinew;
            }
            if -(input_sample_l - self.last_sinew_al) > sinew {
                temp = self.last_sinew_al - sinew;
            }
            self.last_sinew_al = temp;
            self.last_sinew_al = self.last_sinew_al.clamp(-1.0, 1.0);
            input_sample_l = input_sample_l * 0.5 + self.last_sinew_al * 0.5;
            sinew = thresh_sinew_b * f64::cos(self.last_sinew_bl * self.last_sinew_bl);
            if input_sample_l - self.last_sinew_bl > sinew {
                temp = self.last_sinew_bl + sinew;
            }
            if -(input_sample_l - self.last_sinew_bl) > sinew {
                temp = self.last_sinew_bl - sinew;
            }
            self.last_sinew_bl = temp;
            self.last_sinew_bl = self.last_sinew_bl.clamp(-1.0, 1.0);
            input_sample_l = input_sample_l * 0.414 + self.last_sinew_bl * 0.586;
            temp = input_sample_r;
            sinew = thresh_sinew_a * f64::cos(self.last_sinew_ar * self.last_sinew_ar);
            if input_sample_r - self.last_sinew_ar > sinew {
                temp = self.last_sinew_ar + sinew;
            }
            if -(input_sample_r - self.last_sinew_ar) > sinew {
                temp = self.last_sinew_ar - sinew;
            }
            self.last_sinew_ar = temp;
            self.last_sinew_ar = self.last_sinew_ar.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r * 0.5 + self.last_sinew_ar * 0.5;
            sinew = thresh_sinew_b * f64::cos(self.last_sinew_br * self.last_sinew_br);
            if input_sample_r - self.last_sinew_br > sinew {
                temp = self.last_sinew_br + sinew;
            }
            if -(input_sample_r - self.last_sinew_br) > sinew {
                temp = self.last_sinew_br - sinew;
            }
            self.last_sinew_br = temp;
            self.last_sinew_br = self.last_sinew_br.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r * 0.414 + self.last_sinew_br * 0.586;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
