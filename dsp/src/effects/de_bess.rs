//! DeBess · Airwindows (MIT)
use crate::{Descriptor, Kernel, Menu, Parameter};

const MODES: Menu = Menu::with_selector(&["Vox", "Ess"], |x, _| usize::from(x > 0.49999));

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeBess",
    "rsdebs",
    &[
        Parameter::new("Intense", 0.0),
        Parameter::new("Sharp", 0.5),
        Parameter::new("Depth", 0.5),
        Parameter::new("Filter", 0.5),
        Parameter::new("Sense", 0.0).menu(MODES),
    ],
);

#[derive(Debug)]
struct State {
    s_l: [f64; 41],
    m_l: [f64; 41],
    ratio_al: f64,
    ratio_bl: f64,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    s_r: [f64; 41],
    m_r: [f64; 41],
    ratio_ar: f64,
    ratio_br: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            s_l: [0.0; 41],
            m_l: [0.0; 41],
            ratio_al: 0.0,
            ratio_bl: 1.0,
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            s_r: [0.0; 41],
            m_r: [0.0; 41],
            ratio_ar: 0.0,
            ratio_br: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            flip: false,
            noise: crate::noise::Stereo::default(),
        };
        state.ratio_al = state.ratio_bl;
        state.ratio_br = 1.0;
        state.ratio_ar = state.ratio_br;
        state.flip = false;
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
        let &[control_intense, control_sharp, control_depth, control_filter, control_sense] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let intensity = f64::powf(f64::from(control_intense), 5.0) * (8192.0 / overallscale);
        let mut sharpness = f64::from(control_sharp) * 40.0;
        if sharpness < 2.0 {
            sharpness = 2.0;
        }
        let speed: f64 = 0.1 / sharpness;
        let depth: f64 = 1.0 / (f64::from(control_depth) + 0.0001);
        let iir_amount = f64::from(control_filter);
        let monitoring = MODES.index(control_sense) == 1;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.s_l[0] = input_sample_l;
            self.s_r[0] = input_sample_r;
            {
                let mut x: i32 = sharpness as i32;
                while x > 0 {
                    self.s_l[x as usize] = self.s_l[(x - 1) as usize];
                    self.s_r[x as usize] = self.s_r[(x - 1) as usize];
                    x -= 1;
                }
            }
            self.m_l[1] = (self.s_l[1] - self.s_l[2]) * ((self.s_l[1] - self.s_l[2]) / 1.3);
            self.m_r[1] = (self.s_r[1] - self.s_r[2]) * ((self.s_r[1] - self.s_r[2]) / 1.3);
            {
                let mut x: i32 = (sharpness - 1.0) as i32;
                while x > 1 {
                    self.m_l[x as usize] = (self.s_l[x as usize] - self.s_l[(x + 1) as usize])
                        * ((self.s_l[(x - 1) as usize] - self.s_l[x as usize]) / 1.3);
                    self.m_r[x as usize] = (self.s_r[x as usize] - self.s_r[(x + 1) as usize])
                        * ((self.s_r[(x - 1) as usize] - self.s_r[x as usize]) / 1.3);
                    x -= 1;
                }
            }
            let mut sense_l = f64::abs(self.m_l[1] - self.m_l[2]) * sharpness * sharpness;
            let mut sense_r = f64::abs(self.m_r[1] - self.m_r[2]) * sharpness * sharpness;
            {
                let mut x: i32 = (sharpness - 1.0) as i32;
                while x > 0 {
                    let mult_l: f64 = f64::abs(self.m_l[x as usize] - self.m_l[(x + 1) as usize])
                        * sharpness
                        * sharpness;
                    if mult_l < 1.0 {
                        sense_l *= mult_l;
                    }
                    let mult_r: f64 = f64::abs(self.m_r[x as usize] - self.m_r[(x + 1) as usize])
                        * sharpness
                        * sharpness;
                    if mult_r < 1.0 {
                        sense_r *= mult_r;
                    }
                    x -= 1;
                }
            }
            sense_l = 1.0 + intensity * intensity * sense_l;
            if sense_l > intensity {
                sense_l = intensity;
            }
            sense_r = 1.0 + intensity * intensity * sense_r;
            if sense_r > intensity {
                sense_r = intensity;
            }
            if self.flip {
                self.iir_sample_al =
                    self.iir_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_ar =
                    self.iir_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
                self.ratio_al = self.ratio_al * (1.0 - speed) + sense_l * speed;
                self.ratio_ar = self.ratio_ar * (1.0 - speed) + sense_r * speed;
                if self.ratio_al > depth {
                    self.ratio_al = depth;
                }
                if self.ratio_ar > depth {
                    self.ratio_ar = depth;
                }
                if self.ratio_al > 1.0 {
                    input_sample_l =
                        self.iir_sample_al + (input_sample_l - self.iir_sample_al) / self.ratio_al;
                }
                if self.ratio_ar > 1.0 {
                    input_sample_r =
                        self.iir_sample_ar + (input_sample_r - self.iir_sample_ar) / self.ratio_ar;
                }
            } else {
                self.iir_sample_bl =
                    self.iir_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
                self.iir_sample_br =
                    self.iir_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
                self.ratio_bl = self.ratio_bl * (1.0 - speed) + sense_l * speed;
                self.ratio_br = self.ratio_br * (1.0 - speed) + sense_r * speed;
                if self.ratio_bl > depth {
                    self.ratio_bl = depth;
                }
                if self.ratio_br > depth {
                    self.ratio_br = depth;
                }
                if self.ratio_bl > 1.0 {
                    input_sample_l =
                        self.iir_sample_bl + (input_sample_l - self.iir_sample_bl) / self.ratio_bl;
                }
                if self.ratio_br > 1.0 {
                    input_sample_r =
                        self.iir_sample_br + (input_sample_r - self.iir_sample_br) / self.ratio_br;
                }
            }
            self.flip = !self.flip;
            if monitoring {
                input_sample_l = *left_sample - input_sample_l;
                input_sample_r = *right_sample - input_sample_r;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
