//! Gatelinked · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Gatelinked",
    "rsgtll",
    &[
        Parameter::new("Threshold", 0.0),
        Parameter::new("Treble Sustain", 1.0),
        Parameter::new("Bass Sustain", 0.5),
        Parameter::new("Attack Speed", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    iir_lowpass_ar: f64,
    iir_lowpass_br: f64,
    iir_highpass_ar: f64,
    iir_highpass_br: f64,
    iir_lowpass_al: f64,
    iir_lowpass_bl: f64,
    iir_highpass_al: f64,
    iir_highpass_bl: f64,
    treblefreq: f64,
    bassfreq: f64,
    flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_lowpass_ar: 0.0,
            iir_lowpass_br: 0.0,
            iir_highpass_ar: 0.0,
            iir_highpass_br: 0.0,
            iir_lowpass_al: 0.0,
            iir_lowpass_bl: 0.0,
            iir_highpass_al: 0.0,
            iir_highpass_bl: 0.0,
            treblefreq: 1.0,
            bassfreq: 0.0,
            flip: false,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_threshold, control_treble_sustain, control_bass_sustain, control_attack_speed, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold = f64::powf(f64::from(control_threshold), 2.0);
        let mut trebledecay = f64::powf(1.0 - f64::from(control_treble_sustain), 2.0) / 4196.0;
        let mut bassdecay = f64::powf(1.0 - f64::from(control_bass_sustain), 2.0) / 8192.0;
        let mut slow_attack = f64::powf(f64::from(control_attack_speed), 3.0) * 3.0 + 0.003;
        let wet = f64::from(control_dry_wet);
        slow_attack /= overallscale;
        trebledecay /= overallscale;
        bassdecay /= overallscale;
        trebledecay += 1.0;
        bassdecay += 1.0;
        let mut attack_speed: f64;
        let mut highest_sample: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if f64::abs(input_sample_l) > f64::abs(input_sample_r) {
                attack_speed = slow_attack - f64::abs(input_sample_l) * slow_attack * 0.5;
                highest_sample = f64::abs(input_sample_l);
            } else {
                attack_speed = slow_attack - f64::abs(input_sample_r) * slow_attack * 0.5;
                highest_sample = f64::abs(input_sample_r);
            }
            if attack_speed < 0.0 {
                attack_speed = 0.0;
            }
            if self.flip {
                if highest_sample > threshold {
                    self.treblefreq += attack_speed;
                    if self.treblefreq > 2.0 {
                        self.treblefreq = 2.0;
                    }
                    self.bassfreq -= attack_speed;
                    self.bassfreq -= attack_speed;
                    if self.bassfreq < 0.0 {
                        self.bassfreq = 0.0;
                    }
                    self.iir_lowpass_bl = input_sample_l;
                    self.iir_lowpass_al = self.iir_lowpass_bl;
                    self.iir_highpass_bl = 0.0;
                    self.iir_highpass_al = self.iir_highpass_bl;
                    self.iir_lowpass_br = input_sample_r;
                    self.iir_lowpass_ar = self.iir_lowpass_br;
                    self.iir_highpass_br = 0.0;
                    self.iir_highpass_ar = self.iir_highpass_br;
                } else {
                    self.treblefreq -= self.bassfreq;
                    self.treblefreq /= trebledecay;
                    self.treblefreq += self.bassfreq;
                    self.bassfreq -= self.treblefreq;
                    self.bassfreq /= bassdecay;
                    self.bassfreq += self.treblefreq;
                }
                if self.treblefreq >= 1.0 {
                    self.iir_lowpass_al = input_sample_l;
                    self.iir_lowpass_ar = input_sample_r;
                } else {
                    self.iir_lowpass_al = self.iir_lowpass_al * (1.0 - self.treblefreq)
                        + input_sample_l * self.treblefreq;
                    self.iir_lowpass_ar = self.iir_lowpass_ar * (1.0 - self.treblefreq)
                        + input_sample_r * self.treblefreq;
                }
                if self.bassfreq > 1.0 {
                    self.bassfreq = 1.0;
                }
                if self.bassfreq > 0.0 {
                    self.iir_highpass_al = self.iir_highpass_al * (1.0 - self.bassfreq)
                        + input_sample_l * self.bassfreq;
                    self.iir_highpass_ar = self.iir_highpass_ar * (1.0 - self.bassfreq)
                        + input_sample_r * self.bassfreq;
                } else {
                    self.iir_highpass_al = 0.0;
                    self.iir_highpass_ar = 0.0;
                }
                if self.treblefreq > self.bassfreq {
                    input_sample_l = self.iir_lowpass_al - self.iir_highpass_al;
                    input_sample_r = self.iir_lowpass_ar - self.iir_highpass_ar;
                } else {
                    input_sample_l = 0.0;
                    input_sample_r = 0.0;
                }
            } else {
                if highest_sample > threshold {
                    self.treblefreq += attack_speed;
                    if self.treblefreq > 2.0 {
                        self.treblefreq = 2.0;
                    }
                    self.bassfreq -= attack_speed;
                    self.bassfreq -= attack_speed;
                    if self.bassfreq < 0.0 {
                        self.bassfreq = 0.0;
                    }
                    self.iir_lowpass_bl = input_sample_l;
                    self.iir_lowpass_al = self.iir_lowpass_bl;
                    self.iir_highpass_bl = 0.0;
                    self.iir_highpass_al = self.iir_highpass_bl;
                    self.iir_lowpass_br = input_sample_r;
                    self.iir_lowpass_ar = self.iir_lowpass_br;
                    self.iir_highpass_br = 0.0;
                    self.iir_highpass_ar = self.iir_highpass_br;
                } else {
                    self.treblefreq -= self.bassfreq;
                    self.treblefreq /= trebledecay;
                    self.treblefreq += self.bassfreq;
                    self.bassfreq -= self.treblefreq;
                    self.bassfreq /= bassdecay;
                    self.bassfreq += self.treblefreq;
                }
                if self.treblefreq >= 1.0 {
                    self.iir_lowpass_bl = input_sample_l;
                    self.iir_lowpass_br = input_sample_r;
                } else {
                    self.iir_lowpass_bl = self.iir_lowpass_bl * (1.0 - self.treblefreq)
                        + input_sample_l * self.treblefreq;
                    self.iir_lowpass_br = self.iir_lowpass_br * (1.0 - self.treblefreq)
                        + input_sample_r * self.treblefreq;
                }
                if self.bassfreq > 1.0 {
                    self.bassfreq = 1.0;
                }
                if self.bassfreq > 0.0 {
                    self.iir_highpass_bl = self.iir_highpass_bl * (1.0 - self.bassfreq)
                        + input_sample_l * self.bassfreq;
                    self.iir_highpass_br = self.iir_highpass_br * (1.0 - self.bassfreq)
                        + input_sample_r * self.bassfreq;
                } else {
                    self.iir_highpass_bl = 0.0;
                    self.iir_highpass_br = 0.0;
                }
                if self.treblefreq > self.bassfreq {
                    input_sample_l = self.iir_lowpass_bl - self.iir_highpass_bl;
                    input_sample_r = self.iir_lowpass_br - self.iir_highpass_br;
                } else {
                    input_sample_l = 0.0;
                    input_sample_r = 0.0;
                }
            }
            input_sample_l = (1.0 - wet) * dry_sample_l + wet * input_sample_l;
            input_sample_r = (1.0 - wet) * dry_sample_r + wet * input_sample_r;
            self.flip = !self.flip;
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            expon = crate::noise::exponent(f64::from(input_sample_r as f32));
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
