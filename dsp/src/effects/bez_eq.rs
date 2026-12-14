//! BezEQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BezEQ",
    "rsbzeq",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("x", 0.618),
        Parameter::new("Mid", 0.5),
        Parameter::new("x", 0.382),
        Parameter::new("Bass", 0.5),
    ],
);

const BEZ_AL: usize = 0;
const BEZ_AR: usize = 1;
const BEZ_BL: usize = 2;
const BEZ_BR: usize = 3;
const BEZ_CL: usize = 4;
const BEZ_CR: usize = 5;
const BEZ_IN_L: usize = 6;
const BEZ_IN_R: usize = 7;
const BEZ_SAMP_L: usize = 10;
const BEZ_SAMP_R: usize = 11;
const BEZ_CYCLE: usize = 12;
#[derive(Debug)]
struct State {
    bez_a: [f64; 13],
    bez_b: [f64; 13],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            bez_a: [0.0; 13],
            bez_b: [0.0; 13],
            noise: crate::noise::Stereo::default(),
        };
        state.bez_a[BEZ_CYCLE] = 1.0;
        state.bez_b[BEZ_CYCLE] = 1.0;
        state
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_treble, control_x, control_mid, control_x3, control_bass] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut treble_gain = f64::from(control_treble) * 2.0;
        treble_gain *= treble_gain;
        let mut derez_a = f64::from(control_x) / overallscale;
        derez_a = derez_a.clamp(0.01, 1.0);
        derez_a = 1.0 / f64::from((1.0 / derez_a) as i32);
        let mut mid_gain = f64::from(control_mid) * 2.0;
        mid_gain *= mid_gain;
        let mut derez_b = f64::powf(f64::from(control_x3), 4.0) / overallscale;
        derez_b = derez_b.clamp(0.0001, 1.0);
        derez_b = 1.0 / f64::from((1.0 / derez_b) as i32);
        let mut bass_gain = f64::from(control_bass) * 2.0;
        bass_gain *= bass_gain;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.bez_a[BEZ_CYCLE] += derez_a;
            self.bez_a[BEZ_SAMP_L] += (input_sample_l + self.bez_a[BEZ_IN_L]) * derez_a;
            self.bez_a[BEZ_IN_L] = input_sample_l;
            self.bez_a[BEZ_SAMP_R] += (input_sample_r + self.bez_a[BEZ_IN_R]) * derez_a;
            self.bez_a[BEZ_IN_R] = input_sample_r;
            if self.bez_a[BEZ_CYCLE] > 1.0 {
                self.bez_a[BEZ_CYCLE] = 0.0;
                self.bez_a[BEZ_CL] = self.bez_a[BEZ_BL];
                self.bez_a[BEZ_BL] = self.bez_a[BEZ_AL];
                self.bez_a[BEZ_AL] = input_sample_l;
                self.bez_a[BEZ_SAMP_L] = 0.0;
                self.bez_a[BEZ_CR] = self.bez_a[BEZ_BR];
                self.bez_a[BEZ_BR] = self.bez_a[BEZ_AR];
                self.bez_a[BEZ_AR] = input_sample_r;
                self.bez_a[BEZ_SAMP_R] = 0.0;
            }
            let mut cbl: f64 = self.bez_a[BEZ_CL] * (1.0 - self.bez_a[BEZ_CYCLE])
                + self.bez_a[BEZ_BL] * self.bez_a[BEZ_CYCLE];
            let mut bal: f64 = self.bez_a[BEZ_BL] * (1.0 - self.bez_a[BEZ_CYCLE])
                + self.bez_a[BEZ_AL] * self.bez_a[BEZ_CYCLE];
            let mut cbal: f64 = (self.bez_a[BEZ_BL]
                + cbl * (1.0 - self.bez_a[BEZ_CYCLE])
                + bal * self.bez_a[BEZ_CYCLE])
                * 0.5;
            let mut mid_l: f64 = cbal;
            let treble_l: f64 = input_sample_l - cbal;
            let mut cbr: f64 = self.bez_a[BEZ_CR] * (1.0 - self.bez_a[BEZ_CYCLE])
                + self.bez_a[BEZ_BR] * self.bez_a[BEZ_CYCLE];
            let mut bar: f64 = self.bez_a[BEZ_BR] * (1.0 - self.bez_a[BEZ_CYCLE])
                + self.bez_a[BEZ_AR] * self.bez_a[BEZ_CYCLE];
            let mut cbar: f64 = (self.bez_a[BEZ_BR]
                + cbr * (1.0 - self.bez_a[BEZ_CYCLE])
                + bar * self.bez_a[BEZ_CYCLE])
                * 0.5;
            let mut mid_r: f64 = cbar;
            let treble_r: f64 = input_sample_r - cbar;
            self.bez_b[BEZ_CYCLE] += derez_b;
            self.bez_b[BEZ_SAMP_L] += (mid_l + self.bez_b[BEZ_IN_L]) * derez_b;
            self.bez_b[BEZ_IN_L] = mid_l;
            self.bez_b[BEZ_SAMP_R] += (mid_r + self.bez_b[BEZ_IN_R]) * derez_b;
            self.bez_b[BEZ_IN_R] = mid_r;
            if self.bez_b[BEZ_CYCLE] > 1.0 {
                self.bez_b[BEZ_CYCLE] = 0.0;
                self.bez_b[BEZ_CL] = self.bez_b[BEZ_BL];
                self.bez_b[BEZ_BL] = self.bez_b[BEZ_AL];
                self.bez_b[BEZ_AL] = input_sample_l;
                self.bez_b[BEZ_SAMP_L] = 0.0;
                self.bez_b[BEZ_CR] = self.bez_b[BEZ_BR];
                self.bez_b[BEZ_BR] = self.bez_b[BEZ_AR];
                self.bez_b[BEZ_AR] = input_sample_r;
                self.bez_b[BEZ_SAMP_R] = 0.0;
            }
            cbl = self.bez_b[BEZ_CL] * (1.0 - self.bez_b[BEZ_CYCLE])
                + self.bez_b[BEZ_BL] * self.bez_b[BEZ_CYCLE];
            bal = self.bez_b[BEZ_BL] * (1.0 - self.bez_b[BEZ_CYCLE])
                + self.bez_b[BEZ_AL] * self.bez_b[BEZ_CYCLE];
            cbal = (self.bez_b[BEZ_BL]
                + cbl * (1.0 - self.bez_b[BEZ_CYCLE])
                + bal * self.bez_b[BEZ_CYCLE])
                * 0.5;
            let bass_l: f64 = cbal;
            mid_l -= bass_l;
            cbr = self.bez_b[BEZ_CR] * (1.0 - self.bez_b[BEZ_CYCLE])
                + self.bez_b[BEZ_BR] * self.bez_b[BEZ_CYCLE];
            bar = self.bez_b[BEZ_BR] * (1.0 - self.bez_b[BEZ_CYCLE])
                + self.bez_b[BEZ_AR] * self.bez_b[BEZ_CYCLE];
            cbar = (self.bez_b[BEZ_BR]
                + cbr * (1.0 - self.bez_b[BEZ_CYCLE])
                + bar * self.bez_b[BEZ_CYCLE])
                * 0.5;
            let bass_r: f64 = cbar;
            mid_r -= bass_r;
            input_sample_l = bass_l * bass_gain + mid_l * mid_gain + treble_l * treble_gain;
            input_sample_r = bass_r * bass_gain + mid_r * mid_gain + treble_r * treble_gain;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
