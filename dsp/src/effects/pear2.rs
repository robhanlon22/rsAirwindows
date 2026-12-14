//! Pear2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pear2",
    "rspeas",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("NonLin", 0.5),
        Parameter::new("Poles", 0.5),
        Parameter::new("Inv/Wet", 1.0),
    ],
);

const PEAR_TOTAL: i32 = 64;
#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    pear: [f64; 64],
    freq_a: f64,
    freq_b: f64,
    non_lin_a: f64,
    non_lin_b: f64,
    wet_a: f64,
    wet_b: f64,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            pear: [0.0; 64],
            freq_a: 0.0,
            freq_b: 0.5,
            non_lin_a: 0.0,
            non_lin_b: 0.0,
            wet_a: 0.0,
            wet_b: 0.0,
        };
        state.freq_a = state.freq_b;
        state.non_lin_b = 0.0;
        state.non_lin_a = state.non_lin_b;
        state.wet_b = 0.5;
        state.wet_a = state.wet_b;
        state
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freq, control_non_lin, control_poles, control_inv_wet] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        self.freq_a = self.freq_b;
        self.freq_b = f64::powf(f64::from(control_freq), 2.0);
        if self.freq_b < 0.0001 {
            self.freq_b = 0.0001;
        }
        self.non_lin_a = self.non_lin_b;
        self.non_lin_b = f64::powf(f64::from(control_non_lin), 2.0);
        let max_poles = f64::powf(f64::from(control_poles), 3.0) * f64::from(PEAR_TOTAL);
        self.wet_a = self.wet_b;
        self.wet_b = f64::from(control_inv_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let freq: f64 = self.freq_a * temp + self.freq_b * (1.0 - temp);
            let non_lin: f64 = self.non_lin_a * temp + self.non_lin_b * (1.0 - temp);
            let mut wet: f64 = self.wet_a * temp + self.wet_b * (1.0 - temp);
            let mut dry: f64 = 2.0 - wet * 2.0;
            if dry > 1.0 {
                dry = 1.0;
            }
            wet = wet * 2.0 - 1.0;
            {
                let mut x: i32 = 0;
                while f64::from(x) < max_poles {
                    let mut di = f64::abs(freq * (1.0 + input_sample_l * non_lin));
                    if di > 1.0 {
                        di = 1.0;
                    }
                    let mut slew: f64 = (input_sample_l - self.pear[x as usize]
                        + self.pear[(x + 1) as usize])
                        * di
                        * 0.5;
                    self.pear[x as usize] = {
                        input_sample_l = di * input_sample_l
                            + (1.0 - di) * (self.pear[x as usize] + self.pear[(x + 1) as usize]);
                        input_sample_l
                    };
                    self.pear[(x + 1) as usize] = slew;
                    di = f64::abs(freq * (1.0 + input_sample_r * non_lin));
                    if di > 1.0 {
                        di = 1.0;
                    }
                    slew = (input_sample_r - self.pear[(x + 2) as usize]
                        + self.pear[(x + 3) as usize])
                        * di
                        * 0.5;
                    self.pear[(x + 2) as usize] = {
                        input_sample_r = di * input_sample_r
                            + (1.0 - di)
                                * (self.pear[(x + 2) as usize] + self.pear[(x + 3) as usize]);
                        input_sample_r
                    };
                    self.pear[(x + 3) as usize] = slew;
                    x = i32::wrapping_add(x, 4);
                }
            }
            input_sample_l *= wet;
            input_sample_r *= wet;
            dry_sample_l *= dry;
            dry_sample_r *= dry;
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
