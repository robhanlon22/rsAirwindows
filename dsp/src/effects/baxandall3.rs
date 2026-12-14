//! Baxandall3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Baxandall3",
    "rsbaxc",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

const BAX_FREQ: usize = 0;
const BAX_RESO: usize = 1;
const BAX_A0: usize = 2;
const BAX_A1: usize = 3;
const BAX_A2: usize = 4;
const BAX_B1: usize = 5;
const BAX_B2: usize = 6;
const BAX_S_LA1: usize = 7;
const BAX_S_LA2: usize = 8;
const BAX_S_RA1: usize = 9;
const BAX_S_RA2: usize = 10;
const BAX_S_LB1: usize = 11;
const BAX_S_LB2: usize = 12;
const BAX_S_RB1: usize = 13;
const BAX_S_RB2: usize = 14;
#[derive(Debug, Default)]
struct State {
    bax_h: [f64; 15],
    bax_l: [f64; 15],
    flip: bool,
    noise: crate::noise::Stereo,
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
        let &[control_input, control_treble, control_bass] = params;
        let input_gain = f64::powf(f64::from(control_input) * 2.0, 2.0);
        let treble_gain = f64::powf(f64::from(control_treble) * 2.0, 2.0);
        let mut treble_freq: f64 = (2000.0 * treble_gain + 200.0) / sample_rate;
        if treble_freq > 0.45 {
            treble_freq = 0.45;
        }
        self.bax_h[BAX_FREQ] = treble_freq;
        self.bax_h[BAX_RESO] = 0.57735026919;
        let mut k = f64::tan(std::f64::consts::PI * self.bax_h[BAX_FREQ]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.bax_h[BAX_RESO] + k * k);
        self.bax_h[BAX_A0] = k * k * norm;
        self.bax_h[BAX_A1] = 2.0 * self.bax_h[BAX_A0];
        self.bax_h[BAX_A2] = self.bax_h[BAX_A0];
        self.bax_h[BAX_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bax_h[BAX_B2] = (1.0 - k / self.bax_h[BAX_RESO] + k * k) * norm;
        let bass_gain = f64::powf(f64::from(control_bass) * 2.0, 2.0);
        let mut bass_freq = f64::powf((1.0 - f64::from(control_bass)) * 2.0, 2.0);
        bass_freq = (2000.0 * bass_freq + 200.0) / sample_rate;
        if bass_freq > 0.45 {
            bass_freq = 0.45;
        }
        self.bax_l[BAX_FREQ] = bass_freq;
        self.bax_l[BAX_RESO] = 0.57735026919;
        k = f64::tan(std::f64::consts::PI * self.bax_l[BAX_FREQ]);
        norm = 1.0 / (1.0 + k / self.bax_l[BAX_RESO] + k * k);
        self.bax_l[BAX_A0] = k * k * norm;
        self.bax_l[BAX_A1] = 2.0 * self.bax_l[BAX_A0];
        self.bax_l[BAX_A2] = self.bax_l[BAX_A0];
        self.bax_l[BAX_B1] = 2.0 * (k * k - 1.0) * norm;
        self.bax_l[BAX_B2] = (1.0 - k / self.bax_l[BAX_RESO] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l = f64::sin(
                (input_sample_l * input_gain)
                    .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
            );
            input_sample_r = f64::sin(
                (input_sample_r * input_gain)
                    .clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
            );
            let mut treble_sample_l: f64;
            let mut treble_sample_r: f64;
            let mut bass_sample_l: f64;
            let mut bass_sample_r: f64;
            if self.flip {
                treble_sample_l = input_sample_l * self.bax_h[BAX_A0] + self.bax_h[BAX_S_LA1];
                self.bax_h[BAX_S_LA1] = input_sample_l * self.bax_h[BAX_A1]
                    - treble_sample_l * self.bax_h[BAX_B1]
                    + self.bax_h[BAX_S_LA2];
                self.bax_h[BAX_S_LA2] =
                    input_sample_l * self.bax_h[BAX_A2] - treble_sample_l * self.bax_h[BAX_B2];
                treble_sample_l = input_sample_l - treble_sample_l;
                treble_sample_r = input_sample_r * self.bax_h[BAX_A0] + self.bax_h[BAX_S_RA1];
                self.bax_h[BAX_S_RA1] = input_sample_r * self.bax_h[BAX_A1]
                    - treble_sample_r * self.bax_h[BAX_B1]
                    + self.bax_h[BAX_S_RA2];
                self.bax_h[BAX_S_RA2] =
                    input_sample_r * self.bax_h[BAX_A2] - treble_sample_r * self.bax_h[BAX_B2];
                treble_sample_r = input_sample_r - treble_sample_r;
                bass_sample_l = input_sample_l * self.bax_l[BAX_A0] + self.bax_l[BAX_S_LA1];
                self.bax_l[BAX_S_LA1] = input_sample_l * self.bax_l[BAX_A1]
                    - bass_sample_l * self.bax_l[BAX_B1]
                    + self.bax_l[BAX_S_LA2];
                self.bax_l[BAX_S_LA2] =
                    input_sample_l * self.bax_l[BAX_A2] - bass_sample_l * self.bax_l[BAX_B2];
                bass_sample_r = input_sample_r * self.bax_l[BAX_A0] + self.bax_l[BAX_S_RA1];
                self.bax_l[BAX_S_RA1] = input_sample_r * self.bax_l[BAX_A1]
                    - bass_sample_r * self.bax_l[BAX_B1]
                    + self.bax_l[BAX_S_RA2];
                self.bax_l[BAX_S_RA2] =
                    input_sample_r * self.bax_l[BAX_A2] - bass_sample_r * self.bax_l[BAX_B2];
            } else {
                treble_sample_l = input_sample_l * self.bax_h[BAX_A0] + self.bax_h[BAX_S_LB1];
                self.bax_h[BAX_S_LB1] = input_sample_l * self.bax_h[BAX_A1]
                    - treble_sample_l * self.bax_h[BAX_B1]
                    + self.bax_h[BAX_S_LB2];
                self.bax_h[BAX_S_LB2] =
                    input_sample_l * self.bax_h[BAX_A2] - treble_sample_l * self.bax_h[BAX_B2];
                treble_sample_l = input_sample_l - treble_sample_l;
                treble_sample_r = input_sample_r * self.bax_h[BAX_A0] + self.bax_h[BAX_S_RB1];
                self.bax_h[BAX_S_RB1] = input_sample_r * self.bax_h[BAX_A1]
                    - treble_sample_r * self.bax_h[BAX_B1]
                    + self.bax_h[BAX_S_RB2];
                self.bax_h[BAX_S_RB2] =
                    input_sample_r * self.bax_h[BAX_A2] - treble_sample_r * self.bax_h[BAX_B2];
                treble_sample_r = input_sample_r - treble_sample_r;
                bass_sample_l = input_sample_l * self.bax_l[BAX_A0] + self.bax_l[BAX_S_LB1];
                self.bax_l[BAX_S_LB1] = input_sample_l * self.bax_l[BAX_A1]
                    - bass_sample_l * self.bax_l[BAX_B1]
                    + self.bax_l[BAX_S_LB2];
                self.bax_l[BAX_S_LB2] =
                    input_sample_l * self.bax_l[BAX_A2] - bass_sample_l * self.bax_l[BAX_B2];
                bass_sample_r = input_sample_r * self.bax_l[BAX_A0] + self.bax_l[BAX_S_RB1];
                self.bax_l[BAX_S_RB1] = input_sample_r * self.bax_l[BAX_A1]
                    - bass_sample_r * self.bax_l[BAX_B1]
                    + self.bax_l[BAX_S_RB2];
                self.bax_l[BAX_S_RB2] =
                    input_sample_r * self.bax_l[BAX_A2] - bass_sample_r * self.bax_l[BAX_B2];
            }
            self.flip = !self.flip;
            treble_sample_l *= treble_gain;
            treble_sample_r *= treble_gain;
            bass_sample_l *= bass_gain;
            bass_sample_r *= bass_gain;
            input_sample_l = bass_sample_l + treble_sample_l;
            input_sample_r = bass_sample_r + treble_sample_r;
            input_sample_l = f64::asin(input_sample_l.clamp(-0.99999, 0.99999));
            input_sample_r = f64::asin(input_sample_r.clamp(-0.99999, 0.99999));
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
