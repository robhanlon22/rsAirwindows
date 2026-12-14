//! DeEss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeEss",
    "rsdess",
    &[
        Parameter::new("Intense", 0.0),
        Parameter::new("Max DS", 0.5).curve(|x| (x - 1.0) * 48.0),
        Parameter::new("Freq", 0.5),
    ],
);

#[derive(Debug)]
struct State {
    s1_l: f64,
    s2_l: f64,
    s3_l: f64,
    m1_l: f64,
    m2_l: f64,
    ratio_al: f64,
    ratio_bl: f64,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    s1_r: f64,
    s2_r: f64,
    s3_r: f64,
    m1_r: f64,
    m2_r: f64,
    ratio_ar: f64,
    ratio_br: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    flip: bool,
    noise: crate::noise::Stereo,
    noisesource_l: i32,
    noisesource_r: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            s1_l: 0.0,
            s2_l: 0.0,
            s3_l: 0.0,
            m1_l: 0.0,
            m2_l: 0.0,
            ratio_al: 1.0,
            ratio_bl: 1.0,
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            s1_r: 0.0,
            s2_r: 0.0,
            s3_r: 0.0,
            m1_r: 0.0,
            m2_r: 0.0,
            ratio_ar: 1.0,
            ratio_br: 1.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            flip: false,
            noise: crate::noise::Stereo::default(),
            noisesource_l: 0,
            noisesource_r: 850010,
        }
    }
}
// Isolated peaks above unity give the original filter a negative weight.
// Preserve those transients, but bound the filter memory to full scale so
// consecutive peaks cannot amplify it indefinitely. The dry path is untouched.
fn update_filter(previous: f64, input: f64, amount: f64) -> f64 {
    (previous * (1.0 - amount) + input * amount).clamp(-1.0, 1.0)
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
        let &[control_intense, control_max_ds, control_freq] = params;
        let overallscale = crate::math::scale(sample_rate);
        let intensity = f64::powf(f64::from(control_intense), 5.0) * (8192.0 / overallscale);
        let maxdess: f64 = 1.0 / f64::powf(10.0, (f64::from(control_max_ds) - 1.0) * 48.0 / 20.0);
        let iir_amount = f64::powf(f64::from(control_freq), 2.0) / overallscale;
        let mut offset: f64;
        let mut sense: f64;
        let mut recovery: f64;
        let mut attackspeed: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            input_sample_l = crate::noise::residue(input_sample_l, &mut self.noisesource_l);
            input_sample_r = crate::noise::residue(input_sample_r, &mut self.noisesource_r);
            self.s3_l = self.s2_l;
            self.s2_l = self.s1_l;
            self.s1_l = input_sample_l;
            self.m1_l = (self.s1_l - self.s2_l) * ((self.s1_l - self.s2_l) / 1.3);
            self.m2_l = (self.s2_l - self.s3_l) * ((self.s1_l - self.s2_l) / 1.3);
            sense = f64::abs((self.m1_l - self.m2_l) * ((self.m1_l - self.m2_l) / 1.3));
            attackspeed = 7.0 + sense * 1024.0;
            sense = 1.0 + intensity * intensity * sense;
            if sense > intensity {
                sense = intensity;
            }
            recovery = 1.0 + 0.01 / sense;
            offset = 1.0 - input_sample_l.abs();
            if self.flip {
                self.iir_sample_al =
                    update_filter(self.iir_sample_al, input_sample_l, offset * iir_amount);
                if self.ratio_al < sense {
                    self.ratio_al = (self.ratio_al * attackspeed + sense) / (attackspeed + 1.0);
                } else {
                    self.ratio_al = 1.0 + (self.ratio_al - 1.0) / recovery;
                }
                if self.ratio_al > maxdess {
                    self.ratio_al = maxdess;
                }
                input_sample_l =
                    self.iir_sample_al + (input_sample_l - self.iir_sample_al) / self.ratio_al;
            } else {
                self.iir_sample_bl =
                    update_filter(self.iir_sample_bl, input_sample_l, offset * iir_amount);
                if self.ratio_bl < sense {
                    self.ratio_bl = (self.ratio_bl * attackspeed + sense) / (attackspeed + 1.0);
                } else {
                    self.ratio_bl = 1.0 + (self.ratio_bl - 1.0) / recovery;
                }
                if self.ratio_bl > maxdess {
                    self.ratio_bl = maxdess;
                }
                input_sample_l =
                    self.iir_sample_bl + (input_sample_l - self.iir_sample_bl) / self.ratio_bl;
            }
            self.s3_r = self.s2_r;
            self.s2_r = self.s1_r;
            self.s1_r = input_sample_r;
            self.m1_r = (self.s1_r - self.s2_r) * ((self.s1_r - self.s2_r) / 1.3);
            self.m2_r = (self.s2_r - self.s3_r) * ((self.s1_r - self.s2_r) / 1.3);
            sense = f64::abs((self.m1_r - self.m2_r) * ((self.m1_r - self.m2_r) / 1.3));
            attackspeed = 7.0 + sense * 1024.0;
            sense = 1.0 + intensity * intensity * sense;
            if sense > intensity {
                sense = intensity;
            }
            recovery = 1.0 + 0.01 / sense;
            offset = 1.0 - input_sample_r.abs();
            if self.flip {
                self.iir_sample_ar =
                    update_filter(self.iir_sample_ar, input_sample_r, offset * iir_amount);
                if self.ratio_ar < sense {
                    self.ratio_ar = (self.ratio_ar * attackspeed + sense) / (attackspeed + 1.0);
                } else {
                    self.ratio_ar = 1.0 + (self.ratio_ar - 1.0) / recovery;
                }
                if self.ratio_ar > maxdess {
                    self.ratio_ar = maxdess;
                }
                input_sample_r =
                    self.iir_sample_ar + (input_sample_r - self.iir_sample_ar) / self.ratio_ar;
            } else {
                self.iir_sample_br =
                    update_filter(self.iir_sample_br, input_sample_r, offset * iir_amount);
                if self.ratio_br < sense {
                    self.ratio_br = (self.ratio_br * attackspeed + sense) / (attackspeed + 1.0);
                } else {
                    self.ratio_br = 1.0 + (self.ratio_br - 1.0) / recovery;
                }
                if self.ratio_br > maxdess {
                    self.ratio_br = maxdess;
                }
                input_sample_r =
                    self.iir_sample_br + (input_sample_r - self.iir_sample_br) / self.ratio_br;
            }
            self.flip = !self.flip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
