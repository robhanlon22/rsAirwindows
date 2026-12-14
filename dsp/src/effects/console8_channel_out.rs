//! Console8ChannelOut · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console8ChannelOut",
    "rsc8co",
    &[Parameter::new("Fader", 0.5)],
);

#[derive(Debug)]
struct State {
    in_trim_a: f64,
    in_trim_b: f64,
    hsr: bool,
    fix: crate::biquad::Stereo,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            in_trim_a: 0.5,
            in_trim_b: 0.5,
            hsr: false,
            fix: Default::default(),
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_fader] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        self.hsr = sample_rate > 49000.0;
        self.fix.freq = 24000.0 / sample_rate;
        self.fix.reso = 3.51333709;
        self.fix.tune_lowpass();
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_fader) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let position: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let in_trim: f64 = self.in_trim_a * position + self.in_trim_b * (1.0 - position);
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            if self.hsr {
                let mut out_sample: f64 = self.fix.left(input_sample_l);
                input_sample_l = out_sample;
                out_sample = self.fix.right(input_sample_r);
                input_sample_r = out_sample;
            }
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
