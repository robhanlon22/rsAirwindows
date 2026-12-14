//! Console0Channel · Airwindows (MIT)
use crate::{bit_shift, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console0Channel",
    "rscn0c",
    &[Parameter::new("Vol", 0.5), Parameter::new("Pan", 0.5)],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    avg_al: f64,
    avg_ar: f64,
    avg_bl: f64,
    avg_br: f64,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[volume, pan] = params;
        let [gain_l, gain_r] = bit_shift::pan(bit_shift::volume_steps(volume), pan);
        let mut temp: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            temp = input_sample_l;
            input_sample_l = (input_sample_l + self.avg_al) * 0.5;
            self.avg_al = temp;
            temp = input_sample_r;
            input_sample_r = (input_sample_r + self.avg_ar) * 0.5;
            self.avg_ar = temp;
            input_sample_l *= gain_l;
            input_sample_r *= gain_r;
            input_sample_l = input_sample_l.clamp(-1.4137166941154, 1.4137166941154);
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l / 2.0 * (2.8274333882308 - input_sample_l);
            } else {
                input_sample_l = -(input_sample_l / -2.0) * (2.8274333882308 + input_sample_l);
            }
            input_sample_r = input_sample_r.clamp(-1.4137166941154, 1.4137166941154);
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r / 2.0 * (2.8274333882308 - input_sample_r);
            } else {
                input_sample_r = -(input_sample_r / -2.0) * (2.8274333882308 + input_sample_r);
            }
            temp = input_sample_l;
            input_sample_l = (input_sample_l + self.avg_bl) * 0.5;
            self.avg_bl = temp;
            temp = input_sample_r;
            input_sample_r = (input_sample_r + self.avg_br) * 0.5;
            self.avg_br = temp;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
