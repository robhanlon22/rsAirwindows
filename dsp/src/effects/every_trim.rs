//! EveryTrim · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "EveryTrim",
    "rsevtr",
    &[
        Parameter::new("Left", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Right", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Side", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Master", 0.5).linear(-12.0, 12.0).unit("dB"),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_left_val, control_right_val, control_mid, control_side, control_master] =
            params;
        let mut leftgain = f64::powf(10.0, (f64::from(control_left_val) * 24.0 - 12.0) / 20.0);
        let mut rightgain = f64::powf(10.0, (f64::from(control_right_val) * 24.0 - 12.0) / 20.0);
        let midgain = f64::powf(10.0, (f64::from(control_mid) * 24.0 - 12.0) / 20.0);
        let sidegain = f64::powf(10.0, (f64::from(control_side) * 24.0 - 12.0) / 20.0);
        let mastergain = f64::powf(10.0, (f64::from(control_master) * 24.0 - 12.0) / 20.0) * 0.5;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut mid: f64;
        let mut side: f64;
        leftgain *= mastergain;
        rightgain *= mastergain;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            mid = input_sample_l + input_sample_r;
            side = input_sample_l - input_sample_r;
            mid *= midgain;
            side *= sidegain;
            input_sample_l = (mid + side) * leftgain;
            input_sample_r = (mid - side) * rightgain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
