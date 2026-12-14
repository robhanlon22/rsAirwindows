//! Pockey · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pockey",
    "rspock",
    &[
        Parameter::new("DeFreq", 0.0),
        Parameter::new("DeRez", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    last_sample_l: f64,
    held_sample_l: f64,
    last_soften_l: f64,
    position_l: f64,
    last_sample_r: f64,
    held_sample_r: f64,
    last_soften_r: f64,
    position_r: f64,
    freq_a: f64,
    freq_b: f64,
    rez_a: f64,
    rez_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last_sample_l: 0.0,
            held_sample_l: 0.0,
            last_soften_l: 0.0,
            position_l: 0.0,
            last_sample_r: 0.0,
            held_sample_r: 0.0,
            last_soften_r: 0.0,
            position_r: 0.0,
            freq_a: 0.5,
            freq_b: 0.5,
            rez_a: 0.5,
            rez_b: 0.5,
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
        let &[control_de_freq, control_de_rez, control_dry_wet] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let freq_min: f64 = 0.08 / overallscale;
        self.freq_a = self.freq_b;
        self.freq_b = f64::powf(1.0 - f64::from(control_de_freq), 3.0)
            * (0.6180339887498949 - freq_min)
            + freq_min;
        self.rez_a = self.rez_b;
        self.rez_b =
            f64::powf(f64::from(control_de_rez) * 0.6180339887498949, 3.0) + 0.000244140625;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let freq: f64 = self.freq_a * temp + self.freq_b * (1.0 - temp);
            let rez: f64 = self.rez_a * temp + self.rez_b * (1.0 - temp);
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            if input_sample_l > 0.0 {
                input_sample_l = f64::ln(1.0 + 255.0 * f64::abs(input_sample_l)) / f64::ln(255.0);
            }
            if input_sample_l < 0.0 {
                input_sample_l = -f64::ln(1.0 + 255.0 * f64::abs(input_sample_l)) / f64::ln(255.0);
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if input_sample_r > 0.0 {
                input_sample_r = f64::ln(1.0 + 255.0 * f64::abs(input_sample_r)) / f64::ln(255.0);
            }
            if input_sample_r < 0.0 {
                input_sample_r = -f64::ln(1.0 + 255.0 * f64::abs(input_sample_r)) / f64::ln(255.0);
            }
            let mut offset: f64 = input_sample_l;
            if input_sample_l > 0.0 {
                while offset > 0.0 {
                    offset -= rez;
                }
                input_sample_l -= offset;
            }
            if input_sample_l < 0.0 {
                while offset < 0.0 {
                    offset += rez;
                }
                input_sample_l -= offset;
            }
            input_sample_l *= 1.0 - rez;
            offset = input_sample_r;
            if input_sample_r > 0.0 {
                while offset > 0.0 {
                    offset -= rez;
                }
                input_sample_r -= offset;
            }
            if input_sample_r < 0.0 {
                while offset < 0.0 {
                    offset += rez;
                }
                input_sample_r -= offset;
            }
            input_sample_r *= 1.0 - rez;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            if input_sample_l > 0.0 {
                input_sample_l = (f64::powf(256.0, f64::abs(input_sample_l)) - 1.0) / 255.0;
            }
            if input_sample_l < 0.0 {
                input_sample_l = -(f64::powf(256.0, f64::abs(input_sample_l)) - 1.0) / 255.0;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if input_sample_r > 0.0 {
                input_sample_r = (f64::powf(256.0, f64::abs(input_sample_r)) - 1.0) / 255.0;
            }
            if input_sample_r < 0.0 {
                input_sample_r = -(f64::powf(256.0, f64::abs(input_sample_r)) - 1.0) / 255.0;
            }
            self.position_l += freq;
            let mut output_sample: f64 = self.held_sample_l;
            if self.position_l > 1.0 {
                self.position_l -= 1.0;
                self.held_sample_l =
                    self.last_sample_l * self.position_l + input_sample_l * (1.0 - self.position_l);
                output_sample =
                    self.held_sample_l * (1.0 - self.position_l) + output_sample * self.position_l;
            }
            input_sample_l = output_sample;
            let mut slew = f64::abs(input_sample_l - self.last_soften_l) * freq;
            if slew > 0.5 {
                slew = 0.5;
            }
            input_sample_l = input_sample_l * slew + self.last_soften_l * (1.0 - slew);
            self.last_sample_l = dry_sample_l;
            self.last_soften_l = output_sample;
            self.position_r += freq;
            output_sample = self.held_sample_r;
            if self.position_r > 1.0 {
                self.position_r -= 1.0;
                self.held_sample_r =
                    self.last_sample_r * self.position_r + input_sample_r * (1.0 - self.position_r);
                output_sample =
                    self.held_sample_r * (1.0 - self.position_r) + output_sample * self.position_r;
            }
            input_sample_r = output_sample;
            slew = f64::abs(input_sample_r - self.last_soften_r) * freq;
            if slew > 0.5 {
                slew = 0.5;
            }
            input_sample_r = input_sample_r * slew + self.last_soften_r * (1.0 - slew);
            self.last_sample_r = dry_sample_r;
            self.last_soften_r = output_sample;
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
