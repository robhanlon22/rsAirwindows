//! Donut · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Donut",
    "rsdonu",
    &[
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("BaseFrq", 1.0),
        Parameter::new("MoveFrq", 0.5),
        Parameter::new("BaseRes", 0.0),
        Parameter::new("MoveRes", 0.5),
        Parameter::new("Output", 1.0),
    ],
);

const BEZ_A: usize = 0;
const BEZ_B: usize = 1;
const BEZ_C: usize = 2;
const BEZ_CTRL: usize = 3;
const BEZ_CYCLE: usize = 4;
#[derive(Debug)]
struct State {
    bez_comp_l: [f64; 5],
    bez_comp_r: [f64; 5],
    bez_min_l: f64,
    bez_min_r: f64,
    low_l: f64,
    low_r: f64,
    band_l: f64,
    band_r: f64,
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
        let mut state = Self {
            bez_comp_l: [0.0; 5],
            bez_comp_r: [0.0; 5],
            bez_min_l: 0.0,
            bez_min_r: 0.0,
            low_l: 0.0,
            low_r: 0.0,
            band_l: 0.0,
            band_r: 0.0,
            freq_a: 0.0,
            freq_b: 0.0,
            reso_a: 0.0,
            reso_b: 0.0,
            out_a: 0.0,
            out_b: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.bez_comp_l[BEZ_CYCLE] = 1.0;
        state.bez_comp_r[BEZ_CYCLE] = 1.0;
        state.band_r = 0.0;
        state.low_r = 0.0;
        state.band_l = 0.0;
        state.low_l = state.band_l;
        state.freq_b = 0.5;
        state.freq_a = state.freq_b;
        state.reso_b = 0.5;
        state.reso_a = state.reso_b;
        state.out_b = 1.0;
        state.out_a = state.out_b;
        state
    }
}

impl Kernel<7> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_attack, control_release, control_base_frq, control_move_frq, control_base_res, control_move_res, control_output] =
            params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        let mut bez_rez = f64::powf(1.0 - f64::from(control_attack), 6.0) / overallscale;
        let mut slo_rez = f64::powf(1.0 - f64::from(control_release), 6.0) / overallscale;
        bez_rez = bez_rez.clamp(1e-05, 1.0);
        slo_rez = slo_rez.clamp(1e-05, 1.0);
        self.freq_a = self.freq_b;
        self.reso_a = self.reso_b;
        self.out_a = self.out_b;
        self.freq_b = f64::powf(f64::from(control_base_frq), overallscale + 1.0) * 1.225;
        let mov_freq = f64::from(control_move_frq) * 2.0 - 1.0;
        self.reso_b = f64::powf(1.0 - f64::from(control_base_res), 2.0);
        if self.reso_b < 0.001 {
            self.reso_b = 0.001;
        }
        let mov_reso = f64::from(control_move_res) * -2.0 + 1.0;
        self.out_b = f64::from(control_output) / f64::sqrt(self.reso_b);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let freq: f64 = self.freq_a * temp + self.freq_b * (1.0 - temp);
            let reso: f64 = self.reso_a * temp + self.reso_b * (1.0 - temp);
            let out: f64 = self.out_a * temp + self.out_b * (1.0 - temp);
            let mut ctrl = f64::abs(input_sample_l);
            self.bez_min_l = f64::max(self.bez_min_l - slo_rez, ctrl);
            self.bez_comp_l[BEZ_CYCLE] += bez_rez;
            self.bez_comp_l[BEZ_CTRL] += self.bez_min_l * bez_rez;
            if self.bez_comp_l[BEZ_CYCLE] > 1.0 {
                self.bez_comp_l[BEZ_CYCLE] -= 1.0;
                self.bez_comp_l[BEZ_C] = self.bez_comp_l[BEZ_B];
                self.bez_comp_l[BEZ_B] = self.bez_comp_l[BEZ_A];
                self.bez_comp_l[BEZ_A] = self.bez_comp_l[BEZ_CTRL];
                self.bez_comp_l[BEZ_CTRL] = 0.0;
            }
            let mut cb: f64 = self.bez_comp_l[BEZ_C] * (1.0 - self.bez_comp_l[BEZ_CYCLE])
                + self.bez_comp_l[BEZ_B] * self.bez_comp_l[BEZ_CYCLE];
            let mut ba: f64 = self.bez_comp_l[BEZ_B] * (1.0 - self.bez_comp_l[BEZ_CYCLE])
                + self.bez_comp_l[BEZ_A] * self.bez_comp_l[BEZ_CYCLE];
            let mut cba: f64 = (self.bez_comp_l[BEZ_B]
                + cb * (1.0 - self.bez_comp_l[BEZ_CYCLE])
                + ba * self.bez_comp_l[BEZ_CYCLE])
                * 0.5;
            let mut m_freq: f64 =
                f64::min(f64::max(freq + cba * mov_freq, 0.004 / overallscale), 1.225);
            let mut m_reso: f64 = (reso + cba * mov_reso).clamp(0.001, 1.0);
            self.low_l += m_freq * self.band_l;
            self.band_l += m_freq * (m_reso * input_sample_l - self.low_l - m_reso * self.band_l);
            input_sample_l = (self.low_l - f64::sin(self.band_l * 0.5)) * out;
            ctrl = f64::abs(input_sample_r);
            self.bez_min_r = f64::max(self.bez_min_r - slo_rez, ctrl);
            self.bez_comp_r[BEZ_CYCLE] += bez_rez;
            self.bez_comp_r[BEZ_CTRL] += self.bez_min_r * bez_rez;
            if self.bez_comp_r[BEZ_CYCLE] > 1.0 {
                self.bez_comp_r[BEZ_CYCLE] -= 1.0;
                self.bez_comp_r[BEZ_C] = self.bez_comp_r[BEZ_B];
                self.bez_comp_r[BEZ_B] = self.bez_comp_r[BEZ_A];
                self.bez_comp_r[BEZ_A] = self.bez_comp_r[BEZ_CTRL];
                self.bez_comp_r[BEZ_CTRL] = 0.0;
            }
            cb = self.bez_comp_r[BEZ_C] * (1.0 - self.bez_comp_r[BEZ_CYCLE])
                + self.bez_comp_r[BEZ_B] * self.bez_comp_r[BEZ_CYCLE];
            ba = self.bez_comp_r[BEZ_B] * (1.0 - self.bez_comp_r[BEZ_CYCLE])
                + self.bez_comp_r[BEZ_A] * self.bez_comp_r[BEZ_CYCLE];
            cba = (self.bez_comp_r[BEZ_B]
                + cb * (1.0 - self.bez_comp_r[BEZ_CYCLE])
                + ba * self.bez_comp_r[BEZ_CYCLE])
                * 0.5;
            m_freq = f64::min(f64::max(freq + cba * mov_freq, 0.004 / overallscale), 1.225);
            m_reso = (reso + cba * mov_reso).clamp(0.001, 1.0);
            self.low_r += m_freq * self.band_r;
            self.band_r += m_freq * (m_reso * input_sample_r - self.low_r - m_reso * self.band_r);
            input_sample_r = (self.low_r - f64::sin(self.band_r * 0.5)) * out;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
