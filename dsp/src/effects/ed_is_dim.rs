//! EdIsDim · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("EdIsDim", "rseddm", &[Parameter::new("ediS/diM", 0.5)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_edi_s_di_m] = params;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut mid: f64;
        let mut side: f64;
        let midgain = f64::from(control_edi_s_di_m) * 2.0;
        let sidegain: f64 = 2.0 - midgain;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= midgain;
            input_sample_r *= sidegain;
            mid = (input_sample_l + input_sample_r) / 2.0;
            side = (input_sample_l - input_sample_r) / 2.0;
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            if precision.is_single() {
                crate::noise::dither(&mut mid, self.noise.left, 5.5e-36);
                crate::noise::dither(&mut side, self.noise.right, 5.5e-36);
            }
            *left_sample = mid;
            *right_sample = side;
        }
    }
}
