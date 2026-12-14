//! Baxandall · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Baxandall",
    "rsbaxa",
    &[
        Parameter::new("Treble", 0.5).linear(-15.0, 15.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-15.0, 15.0).unit("dB"),
        Parameter::new("Output", 0.5).linear(-15.0, 15.0).unit("dB"),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    treble_al: [f64; 9],
    treble_bl: [f64; 9],
    bass_al: [f64; 9],
    bass_bl: [f64; 9],
    treble_ar: [f64; 9],
    treble_br: [f64; 9],
    bass_ar: [f64; 9],
    bass_br: [f64; 9],
    flip: bool,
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
        let &[control_treble, control_bass, control_output] = params;
        let treble_gain = f64::powf(10.0, (f64::from(control_treble) * 30.0 - 15.0) / 20.0);
        let mut treble_freq: f64 = 4410.0 * treble_gain / sample_rate;
        if treble_freq > 0.45 {
            treble_freq = 0.45;
        }
        self.treble_al[0] = {
            self.treble_bl[0] = {
                self.treble_ar[0] = {
                    self.treble_br[0] = treble_freq;
                    self.treble_br[0]
                };
                self.treble_ar[0]
            };
            self.treble_bl[0]
        };
        let bass_gain = f64::powf(10.0, (f64::from(control_bass) * 30.0 - 15.0) / 20.0);
        let mut bass_freq = f64::powf(10.0, -(f64::from(control_bass) * 30.0 - 15.0) / 20.0);
        bass_freq = 8820.0 * bass_freq / sample_rate;
        if bass_freq > 0.45 {
            bass_freq = 0.45;
        }
        self.bass_al[0] = {
            self.bass_bl[0] = {
                self.bass_ar[0] = {
                    self.bass_br[0] = bass_freq;
                    self.bass_br[0]
                };
                self.bass_ar[0]
            };
            self.bass_bl[0]
        };
        self.treble_al[1] = {
            self.treble_bl[1] = {
                self.treble_ar[1] = {
                    self.treble_br[1] = 0.4;
                    self.treble_br[1]
                };
                self.treble_ar[1]
            };
            self.treble_bl[1]
        };
        self.bass_al[1] = {
            self.bass_bl[1] = {
                self.bass_ar[1] = {
                    self.bass_br[1] = 0.2;
                    self.bass_br[1]
                };
                self.bass_ar[1]
            };
            self.bass_bl[1]
        };
        let output = f64::powf(10.0, (f64::from(control_output) * 30.0 - 15.0) / 20.0);
        let mut k = f64::tan(std::f64::consts::PI * self.treble_al[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.treble_al[1] + k * k);
        self.treble_bl[2] = {
            self.treble_al[2] = {
                self.treble_br[2] = {
                    self.treble_ar[2] = k * k * norm;
                    self.treble_ar[2]
                };
                self.treble_br[2]
            };
            self.treble_al[2]
        };
        self.treble_bl[3] = {
            self.treble_al[3] = {
                self.treble_br[3] = {
                    self.treble_ar[3] = 2.0 * self.treble_al[2];
                    self.treble_ar[3]
                };
                self.treble_br[3]
            };
            self.treble_al[3]
        };
        self.treble_bl[4] = {
            self.treble_al[4] = {
                self.treble_br[4] = {
                    self.treble_ar[4] = self.treble_al[2];
                    self.treble_ar[4]
                };
                self.treble_br[4]
            };
            self.treble_al[4]
        };
        self.treble_bl[5] = {
            self.treble_al[5] = {
                self.treble_br[5] = {
                    self.treble_ar[5] = 2.0 * (k * k - 1.0) * norm;
                    self.treble_ar[5]
                };
                self.treble_br[5]
            };
            self.treble_al[5]
        };
        self.treble_bl[6] = {
            self.treble_al[6] = {
                self.treble_br[6] = {
                    self.treble_ar[6] = (1.0 - k / self.treble_al[1] + k * k) * norm;
                    self.treble_ar[6]
                };
                self.treble_br[6]
            };
            self.treble_al[6]
        };
        k = f64::tan(std::f64::consts::PI * self.bass_al[0]);
        norm = 1.0 / (1.0 + k / self.bass_al[1] + k * k);
        self.bass_bl[2] = {
            self.bass_al[2] = {
                self.bass_br[2] = {
                    self.bass_ar[2] = k * k * norm;
                    self.bass_ar[2]
                };
                self.bass_br[2]
            };
            self.bass_al[2]
        };
        self.bass_bl[3] = {
            self.bass_al[3] = {
                self.bass_br[3] = {
                    self.bass_ar[3] = 2.0 * self.bass_al[2];
                    self.bass_ar[3]
                };
                self.bass_br[3]
            };
            self.bass_al[3]
        };
        self.bass_bl[4] = {
            self.bass_al[4] = {
                self.bass_br[4] = {
                    self.bass_ar[4] = self.bass_al[2];
                    self.bass_ar[4]
                };
                self.bass_br[4]
            };
            self.bass_al[4]
        };
        self.bass_bl[5] = {
            self.bass_al[5] = {
                self.bass_br[5] = {
                    self.bass_ar[5] = 2.0 * (k * k - 1.0) * norm;
                    self.bass_ar[5]
                };
                self.bass_br[5]
            };
            self.bass_al[5]
        };
        self.bass_bl[6] = {
            self.bass_al[6] = {
                self.bass_br[6] = {
                    self.bass_ar[6] = (1.0 - k / self.bass_al[1] + k * k) * norm;
                    self.bass_ar[6]
                };
                self.bass_br[6]
            };
            self.bass_al[6]
        };
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if output != 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = f64::sin(input_sample_r);
            let mut treble_sample_l: f64;
            let mut bass_sample_l: f64;
            let mut treble_sample_r: f64;
            let mut bass_sample_r: f64;
            if self.flip {
                treble_sample_l = input_sample_l * self.treble_al[2] + self.treble_al[7];
                self.treble_al[7] = input_sample_l * self.treble_al[3]
                    - treble_sample_l * self.treble_al[5]
                    + self.treble_al[8];
                self.treble_al[8] =
                    input_sample_l * self.treble_al[4] - treble_sample_l * self.treble_al[6];
                treble_sample_l = input_sample_l - treble_sample_l;
                bass_sample_l = input_sample_l * self.bass_al[2] + self.bass_al[7];
                self.bass_al[7] = input_sample_l * self.bass_al[3]
                    - bass_sample_l * self.bass_al[5]
                    + self.bass_al[8];
                self.bass_al[8] =
                    input_sample_l * self.bass_al[4] - bass_sample_l * self.bass_al[6];
                treble_sample_r = input_sample_r * self.treble_ar[2] + self.treble_ar[7];
                self.treble_ar[7] = input_sample_r * self.treble_ar[3]
                    - treble_sample_r * self.treble_ar[5]
                    + self.treble_ar[8];
                self.treble_ar[8] =
                    input_sample_r * self.treble_ar[4] - treble_sample_r * self.treble_ar[6];
                treble_sample_r = input_sample_r - treble_sample_r;
                bass_sample_r = input_sample_r * self.bass_ar[2] + self.bass_ar[7];
                self.bass_ar[7] = input_sample_r * self.bass_ar[3]
                    - bass_sample_r * self.bass_ar[5]
                    + self.bass_ar[8];
                self.bass_ar[8] =
                    input_sample_r * self.bass_ar[4] - bass_sample_r * self.bass_ar[6];
            } else {
                treble_sample_l = input_sample_l * self.treble_bl[2] + self.treble_bl[7];
                self.treble_bl[7] = input_sample_l * self.treble_bl[3]
                    - treble_sample_l * self.treble_bl[5]
                    + self.treble_bl[8];
                self.treble_bl[8] =
                    input_sample_l * self.treble_bl[4] - treble_sample_l * self.treble_bl[6];
                treble_sample_l = input_sample_l - treble_sample_l;
                bass_sample_l = input_sample_l * self.bass_bl[2] + self.bass_bl[7];
                self.bass_bl[7] = input_sample_l * self.bass_bl[3]
                    - bass_sample_l * self.bass_bl[5]
                    + self.bass_bl[8];
                self.bass_bl[8] =
                    input_sample_l * self.bass_bl[4] - bass_sample_l * self.bass_bl[6];
                treble_sample_r = input_sample_r * self.treble_br[2] + self.treble_br[7];
                self.treble_br[7] = input_sample_r * self.treble_br[3]
                    - treble_sample_r * self.treble_br[5]
                    + self.treble_br[8];
                self.treble_br[8] =
                    input_sample_r * self.treble_br[4] - treble_sample_r * self.treble_br[6];
                treble_sample_r = input_sample_r - treble_sample_r;
                bass_sample_r = input_sample_r * self.bass_br[2] + self.bass_br[7];
                self.bass_br[7] = input_sample_r * self.bass_br[3]
                    - bass_sample_r * self.bass_br[5]
                    + self.bass_br[8];
                self.bass_br[8] =
                    input_sample_r * self.bass_br[4] - bass_sample_r * self.bass_br[6];
            }
            self.flip = !self.flip;
            treble_sample_l *= treble_gain;
            bass_sample_l *= bass_gain;
            input_sample_l = bass_sample_l + treble_sample_l;
            treble_sample_r *= treble_gain;
            bass_sample_r *= bass_gain;
            input_sample_r = bass_sample_r + treble_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r = f64::asin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
