//! Baxandall2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Baxandall2",
    "rsbaxb",
    &[
        Parameter::new("Treble", 0.5).linear(-24.0, 24.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-24.0, 24.0).unit("dB"),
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

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_treble, control_bass] = params;
        let treble_gain = f64::powf(10.0, (f64::from(control_treble) * 48.0 - 24.0) / 20.0);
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
        let bass_gain = f64::powf(10.0, (f64::from(control_bass) * 48.0 - 24.0) / 20.0);
        let mut bass_freq = f64::powf(10.0, -(f64::from(control_bass) * 48.0 - 24.0) / 20.0);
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
                crate::biquad::bound_history::<16>(&mut self.treble_al, 7);
                treble_sample_l = input_sample_l - treble_sample_l;
                bass_sample_l = input_sample_l * self.bass_al[2] + self.bass_al[7];
                self.bass_al[7] = input_sample_l * self.bass_al[3]
                    - bass_sample_l * self.bass_al[5]
                    + self.bass_al[8];
                self.bass_al[8] =
                    input_sample_l * self.bass_al[4] - bass_sample_l * self.bass_al[6];
                crate::biquad::bound_history::<16>(&mut self.bass_al, 7);
                treble_sample_r = input_sample_r * self.treble_ar[2] + self.treble_ar[7];
                self.treble_ar[7] = input_sample_r * self.treble_ar[3]
                    - treble_sample_r * self.treble_ar[5]
                    + self.treble_ar[8];
                self.treble_ar[8] =
                    input_sample_r * self.treble_ar[4] - treble_sample_r * self.treble_ar[6];
                crate::biquad::bound_history::<16>(&mut self.treble_ar, 7);
                treble_sample_r = input_sample_r - treble_sample_r;
                bass_sample_r = input_sample_r * self.bass_ar[2] + self.bass_ar[7];
                self.bass_ar[7] = input_sample_r * self.bass_ar[3]
                    - bass_sample_r * self.bass_ar[5]
                    + self.bass_ar[8];
                self.bass_ar[8] =
                    input_sample_r * self.bass_ar[4] - bass_sample_r * self.bass_ar[6];
                crate::biquad::bound_history::<16>(&mut self.bass_ar, 7);
            } else {
                treble_sample_l = input_sample_l * self.treble_bl[2] + self.treble_bl[7];
                self.treble_bl[7] = input_sample_l * self.treble_bl[3]
                    - treble_sample_l * self.treble_bl[5]
                    + self.treble_bl[8];
                self.treble_bl[8] =
                    input_sample_l * self.treble_bl[4] - treble_sample_l * self.treble_bl[6];
                crate::biquad::bound_history::<16>(&mut self.treble_bl, 7);
                treble_sample_l = input_sample_l - treble_sample_l;
                bass_sample_l = input_sample_l * self.bass_bl[2] + self.bass_bl[7];
                self.bass_bl[7] = input_sample_l * self.bass_bl[3]
                    - bass_sample_l * self.bass_bl[5]
                    + self.bass_bl[8];
                self.bass_bl[8] =
                    input_sample_l * self.bass_bl[4] - bass_sample_l * self.bass_bl[6];
                crate::biquad::bound_history::<16>(&mut self.bass_bl, 7);
                treble_sample_r = input_sample_r * self.treble_br[2] + self.treble_br[7];
                self.treble_br[7] = input_sample_r * self.treble_br[3]
                    - treble_sample_r * self.treble_br[5]
                    + self.treble_br[8];
                self.treble_br[8] =
                    input_sample_r * self.treble_br[4] - treble_sample_r * self.treble_br[6];
                crate::biquad::bound_history::<16>(&mut self.treble_br, 7);
                treble_sample_r = input_sample_r - treble_sample_r;
                bass_sample_r = input_sample_r * self.bass_br[2] + self.bass_br[7];
                self.bass_br[7] = input_sample_r * self.bass_br[3]
                    - bass_sample_r * self.bass_br[5]
                    + self.bass_br[8];
                self.bass_br[8] =
                    input_sample_r * self.bass_br[4] - bass_sample_r * self.bass_br[6];
                crate::biquad::bound_history::<16>(&mut self.bass_br, 7);
            }
            self.flip = !self.flip;
            treble_sample_l *= treble_gain;
            bass_sample_l *= bass_gain;
            input_sample_l = bass_sample_l + treble_sample_l;
            treble_sample_r *= treble_gain;
            bass_sample_r *= bass_gain;
            input_sample_r = bass_sample_r + treble_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
