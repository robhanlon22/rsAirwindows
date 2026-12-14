//! GalacticVibe · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "GalacticVibe",
    "rsglvb",
    &[Parameter::new("Drift", 0.0), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug)]
struct State {
    a_ml: Box<[f64]>,
    a_mr: Box<[f64]>,
    vib_ml: f64,
    vib_mr: f64,
    depth_m: f64,
    oldfpd: f64,
    vib_m: f64,
    count_m: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            a_ml: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ml), 0.0, 3111),
            a_mr: crate::buffer(old.map(|s| &mut s.a_mr), 0.0, 3111),
            vib_ml: 0.0,
            vib_mr: 0.0,
            depth_m: 0.0,
            oldfpd: 429496.7295,
            vib_m: 3.0,
            count_m: 1,
            noise: crate::noise::Stereo::default(),
        };
        {
            let mut count: i32 = 0;
            while count < 3110 {
                state.a_ml[count as usize] = {
                    state.a_mr[count as usize] = 0.0;
                    state.a_mr[count as usize]
                };
                count += 1;
            }
        }
        state.depth_m = 0.0;
        state.vib_mr = 0.0;
        state.vib_ml = 0.0;
        state
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_drift, control_dry_wet] = params;
        let drift = f64::powf(f64::from(control_drift), 3.0) * 0.001;
        let wet = f64::from(control_dry_wet);
        let delay_m: i32 = 256;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.vib_m += self.oldfpd * drift;
            if self.vib_m > std::f64::consts::PI * 2.0 {
                self.vib_m = 0.0;
                self.oldfpd = 0.4294967295 + f64::from(self.noise.left) * 6.18e-11;
            }
            self.a_ml[self.count_m as usize] = input_sample_l;
            self.a_mr[self.count_m as usize] = input_sample_r;
            self.count_m += 1;
            if self.count_m < 0 || self.count_m > delay_m {
                self.count_m = 0;
            }
            let offset_ml: f64 = (f64::sin(self.vib_m) + 1.0) * 127.0;
            let offset_mr: f64 = (f64::sin(self.vib_m + std::f64::consts::PI / 2.0) + 1.0) * 127.0;
            let working_ml: i32 = (f64::from(self.count_m) + offset_ml) as i32;
            let working_mr: i32 = (f64::from(self.count_m) + offset_mr) as i32;
            let mut interpol_ml: f64 = self.a_ml
                [(working_ml - (if working_ml > delay_m { delay_m + 1 } else { 0 })) as usize]
                * (1.0 - (offset_ml - f64::floor(offset_ml)));
            interpol_ml += self.a_ml[(working_ml + 1
                - (if working_ml + 1 > delay_m {
                    delay_m + 1
                } else {
                    0
                })) as usize]
                * (offset_ml - f64::floor(offset_ml));
            let mut interpol_mr: f64 = self.a_mr
                [(working_mr - (if working_mr > delay_m { delay_m + 1 } else { 0 })) as usize]
                * (1.0 - (offset_mr - f64::floor(offset_mr)));
            interpol_mr += self.a_mr[(working_mr + 1
                - (if working_mr + 1 > delay_m {
                    delay_m + 1
                } else {
                    0
                })) as usize]
                * (offset_mr - f64::floor(offset_mr));
            input_sample_l = interpol_ml;
            input_sample_r = interpol_mr;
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
