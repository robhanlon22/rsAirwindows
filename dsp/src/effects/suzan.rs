//! Suzan · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Suzan",
    "rssuza",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Reso", 0.5),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    low_al: f64,
    low_bl: f64,
    low_cl: f64,
    band_al: f64,
    band_bl: f64,
    band_cl: f64,
    low_ar: f64,
    low_br: f64,
    low_cr: f64,
    band_ar: f64,
    band_br: f64,
    band_cr: f64,
    freq_a: f64,
    freq_b: f64,
    reso_a: f64,
    reso_b: f64,
    out_a: f64,
    out_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            low_al: 0.0,
            low_bl: 0.0,
            low_cl: 0.0,
            band_al: 0.0,
            band_bl: 0.0,
            band_cl: 0.0,
            low_ar: 0.0,
            low_br: 0.0,
            low_cr: 0.0,
            band_ar: 0.0,
            band_br: 0.0,
            band_cr: 0.0,
            freq_a: 0.5,
            freq_b: 0.5,
            reso_a: 0.5,
            reso_b: 0.5,
            out_a: 1.0,
            out_b: 1.0,
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let &[control_freq, control_reso, control_output] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.freq_a = self.freq_b;
        self.reso_a = self.reso_b;
        self.out_a = self.out_b;
        self.freq_b = f64::powf(f64::from(control_freq), overallscale + 1.0) * 1.22;
        self.reso_b = f64::powf(1.0 - f64::from(control_reso), 2.0);
        if self.reso_b < 0.001 {
            self.reso_b = 0.001;
        }
        self.out_b = f64::from(control_output) / f64::sqrt(self.reso_b);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let freq: f64 = self.freq_a * temp + self.freq_b * (1.0 - temp);
            let reso: f64 = self.reso_a * temp + self.reso_b * (1.0 - temp);
            let out: f64 = self.out_a * temp + self.out_b * (1.0 - temp);
            self.low_al += freq * self.band_al;
            self.band_al += freq * (reso * input_sample_l - self.low_al - reso * self.band_al);
            input_sample_l = self.low_al - f64::sin(self.band_cl * 0.5);
            self.low_bl += freq * self.band_bl;
            self.band_bl += freq * (reso * input_sample_l - self.low_bl - reso * self.band_bl);
            input_sample_l = self.low_bl - f64::sin(self.band_al * 0.5);
            self.low_cl += freq * self.band_bl;
            self.band_cl += freq * (reso * input_sample_l - self.low_cl - reso * self.band_cl);
            input_sample_l = (self.low_cl + f64::sin(self.band_bl)) * out;
            self.low_ar += freq * self.band_ar;
            self.band_ar += freq * (reso * input_sample_r - self.low_ar - reso * self.band_ar);
            input_sample_r = self.low_ar - f64::sin(self.band_cr * 0.5);
            self.low_br += freq * self.band_br;
            self.band_br += freq * (reso * input_sample_r - self.low_br - reso * self.band_br);
            input_sample_r = self.low_br - f64::sin(self.band_ar * 0.5);
            self.low_cr += freq * self.band_br;
            self.band_cr += freq * (reso * input_sample_r - self.low_cr - reso * self.band_cr);
            input_sample_r = (self.low_cr + f64::sin(self.band_br)) * out;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
