//! Ensemble · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ensemble",
    "rsensm",
    &[
        Parameter::new("Ensemble", 0.5)
            .curve(|x| (x * 46.0 + 2.9).floor())
            .unit("vox"),
        Parameter::new("Fullness", 0.0),
        Parameter::new("Brighten", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    d_l: Box<[f32]>,
    d_r: Box<[f32]>,
    sweep: [f64; 49],
    gcount: i32,
    air_prev_l: f64,
    air_even_l: f64,
    air_odd_l: f64,
    air_factor_l: f64,
    air_prev_r: f64,
    air_even_r: f64,
    air_odd_r: f64,
    air_factor_r: f64,
    fp_flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            noise: crate::noise::Stereo::default(),
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 65540),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 65540),
            sweep: [0.0; 49],
            gcount: 0,
            air_prev_l: 0.0,
            air_even_l: 0.0,
            air_odd_l: 0.0,
            air_factor_l: 0.0,
            air_prev_r: 0.0,
            air_even_r: 0.0,
            air_odd_r: 0.0,
            air_factor_r: 0.0,
            fp_flip: false,
        };
        for count in 0i32..49 {
            state.sweep[count as usize] = std::f64::consts::PI / 2.0;
        }
        state.fp_flip = true;
        state
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_ensemble, control_fullness, control_brighten, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spd = f64::powf(0.4 + f64::from(control_fullness / 12.0f32), 10.0);
        spd *= overallscale;
        let depth: f64 = 0.002 / spd;
        let tupi: f64 = std::f64::consts::PI * 2.0;
        let taps = f64::floor(f64::from(control_ensemble) * 46.0 + 2.9);
        let brighten = f64::from(control_brighten);
        let wet = f64::from(control_dry_wet);
        let hapi: f64 = std::f64::consts::PI / taps;
        let mut offset: f64;
        let mut floffset: f64;
        let mut start: [f64; 49] = [0.0; 49];
        let mut sinoffset: [f64; 49] = [0.0; 49];
        let mut speed: [f64; 49] = [0.0; 49];
        let mut count: i32;
        let mut ensemble: i32;
        let mut temp_l: f64;
        let mut temp_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        {
            count = 1;
            while f64::from(count) <= taps {
                start[count as usize] = depth * f64::from(count);
                sinoffset[count as usize] = hapi * f64::from(count - 1);
                speed[count as usize] = spd / (1.0 + f64::from(count) / taps);
                count += 1;
            }
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            self.air_factor_l = self.air_prev_l - input_sample_l;
            if self.fp_flip {
                self.air_even_l += self.air_factor_l;
                self.air_odd_l -= self.air_factor_l;
                self.air_factor_l = self.air_even_l;
            } else {
                self.air_odd_l += self.air_factor_l;
                self.air_even_l -= self.air_factor_l;
                self.air_factor_l = self.air_odd_l;
            }
            self.air_odd_l = (self.air_odd_l - (self.air_odd_l - self.air_even_l) / 256.0) / 1.0001;
            self.air_even_l =
                (self.air_even_l - (self.air_even_l - self.air_odd_l) / 256.0) / 1.0001;
            self.air_prev_l = input_sample_l;
            input_sample_l += self.air_factor_l * brighten;
            self.air_factor_r = self.air_prev_r - input_sample_r;
            if self.fp_flip {
                self.air_even_r += self.air_factor_r;
                self.air_odd_r -= self.air_factor_r;
                self.air_factor_r = self.air_even_r;
            } else {
                self.air_odd_r += self.air_factor_r;
                self.air_even_r -= self.air_factor_r;
                self.air_factor_r = self.air_odd_r;
            }
            self.air_odd_r = (self.air_odd_r - (self.air_odd_r - self.air_even_r) / 256.0) / 1.0001;
            self.air_even_r =
                (self.air_even_r - (self.air_even_r - self.air_odd_r) / 256.0) / 1.0001;
            self.air_prev_r = input_sample_r;
            input_sample_r += self.air_factor_r * brighten;
            self.fp_flip = !self.fp_flip;
            if self.gcount < 1 || self.gcount > 32767 {
                self.gcount = 32767;
            }
            count = self.gcount;
            self.d_l[(count + 32767) as usize] = {
                self.d_l[count as usize] = {
                    temp_l = input_sample_l;
                    temp_l
                } as f32;
                self.d_l[count as usize]
            };
            self.d_r[(count + 32767) as usize] = {
                self.d_r[count as usize] = {
                    temp_r = input_sample_r;
                    temp_r
                } as f32;
                self.d_r[count as usize]
            };
            {
                ensemble = 1;
                while f64::from(ensemble) <= taps {
                    offset = start[ensemble as usize]
                        + depth
                            * f64::sin(
                                self.sweep[ensemble as usize] + sinoffset[ensemble as usize],
                            );
                    floffset = offset - f64::floor(offset);
                    count = self.gcount + f64::floor(offset) as i32;
                    temp_l += f64::from(self.d_l[count as usize]) * (1.0 - floffset);
                    temp_l += f64::from(self.d_l[(count + 1) as usize]);
                    temp_l += f64::from(self.d_l[(count + 2) as usize]) * floffset;
                    temp_l -= f64::from(
                        (self.d_l[count as usize]
                            - self.d_l[(count + 1) as usize]
                            - (self.d_l[(count + 1) as usize] - self.d_l[(count + 2) as usize]))
                            / 50.0f32,
                    );
                    temp_r += f64::from(self.d_r[count as usize]) * (1.0 - floffset);
                    temp_r += f64::from(self.d_r[(count + 1) as usize]);
                    temp_r += f64::from(self.d_r[(count + 2) as usize]) * floffset;
                    temp_r -= f64::from(
                        (self.d_r[count as usize]
                            - self.d_r[(count + 1) as usize]
                            - (self.d_r[(count + 1) as usize] - self.d_r[(count + 2) as usize]))
                            / 50.0f32,
                    );
                    self.sweep[ensemble as usize] += speed[ensemble as usize];
                    if self.sweep[ensemble as usize] > tupi {
                        self.sweep[ensemble as usize] -= tupi;
                    }
                    ensemble += 1;
                }
            }
            self.gcount -= 1;
            input_sample_l = temp_l / (4.0 * f64::sqrt(taps));
            input_sample_r = temp_r / (4.0 * f64::sqrt(taps));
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
