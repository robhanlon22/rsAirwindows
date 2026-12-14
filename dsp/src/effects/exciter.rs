//! Exciter · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Exciter",
    "rsexci",
    &[Parameter::new("Freq", 0.6), Parameter::new("Excite", 0.0)],
);

#[derive(Debug, Default)]
struct State {
    biquad: [f64; 11],
    noise: crate::noise::Stereo,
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
        let &[control_freq, control_excite] = params;
        self.biquad[0] = (f64::from(control_freq) * 7000.0 + 8000.0) / sample_rate;
        self.biquad[1] = f64::from(control_freq + control_excite) + 0.7071;
        let boost = f64::powf(f64::from(control_excite), 2.0) * 16.0;
        let k = f64::tan(std::f64::consts::PI * self.biquad[0]);
        let norm: f64 = 1.0 / (1.0 + k / self.biquad[1] + k * k);
        self.biquad[2] = k / 0.7071 * norm;
        self.biquad[4] = -self.biquad[2];
        self.biquad[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad[6] = (1.0 - k / self.biquad[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut out_sample_l: f64 = input_sample_l * self.biquad[2] + self.biquad[7];
            self.biquad[7] =
                input_sample_l * self.biquad[3] - out_sample_l * self.biquad[5] + self.biquad[8];
            self.biquad[8] = input_sample_l * self.biquad[4] - out_sample_l * self.biquad[6];
            let mut out_sample_r: f64 = input_sample_r * self.biquad[2] + self.biquad[9];
            self.biquad[9] =
                input_sample_r * self.biquad[3] - out_sample_r * self.biquad[5] + self.biquad[10];
            self.biquad[10] = input_sample_r * self.biquad[4] - out_sample_r * self.biquad[6];
            out_sample_l *= boost;
            out_sample_l = out_sample_l.clamp(-std::f64::consts::PI, std::f64::consts::PI);
            out_sample_l -= f64::sin(out_sample_l);
            out_sample_r *= boost;
            out_sample_r = out_sample_r.clamp(-std::f64::consts::PI, std::f64::consts::PI);
            out_sample_r -= f64::sin(out_sample_r);
            out_sample_l *= boost;
            out_sample_l = out_sample_l.clamp(-std::f64::consts::PI, std::f64::consts::PI);
            out_sample_l = f64::sin(out_sample_l);
            out_sample_r *= boost;
            out_sample_r = out_sample_r.clamp(-std::f64::consts::PI, std::f64::consts::PI);
            out_sample_r = f64::sin(out_sample_r);
            input_sample_l -= out_sample_l;
            input_sample_r -= out_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
