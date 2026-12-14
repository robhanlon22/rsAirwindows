//! TapeDelay2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeDelay2",
    "rstpdm",
    &[
        Parameter::new("Time", 1.0),
        Parameter::new("Regen", 0.0),
        Parameter::new("Freq", 0.5),
        Parameter::new("Reso", 0.0),
        Parameter::new("Flutter", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    prev_sample_l: f64,
    delay_l: f64,
    sweep_l: f64,
    regen_filter_l: [f64; 9],
    out_filter_l: [f64; 9],
    last_ref_l: [f64; 10],
    d_r: Box<[f64]>,
    prev_sample_r: f64,
    delay_r: f64,
    sweep_r: f64,
    regen_filter_r: [f64; 9],
    out_filter_r: [f64; 9],
    last_ref_r: [f64; 10],
    cycle: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 88211),
            prev_sample_l: 0.0,
            delay_l: 0.0,
            sweep_l: 0.0,
            regen_filter_l: [0.0; 9],
            out_filter_l: [0.0; 9],
            last_ref_l: [0.0; 10],
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 88211),
            prev_sample_r: 0.0,
            delay_r: 0.0,
            sweep_r: 0.0,
            regen_filter_r: [0.0; 9],
            out_filter_r: [0.0; 9],
            last_ref_r: [0.0; 10],
            cycle: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_time, control_regen, control_freq, control_reso, control_flutter, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        if self.cycle > cycle_end - 1 {
            self.cycle = cycle_end - 1;
        }
        let base_speed = f64::powf(f64::from(control_time), 4.0) * 25.0 + 1.0;
        let feedback = f64::powf(f64::from(control_regen), 2.0);
        self.regen_filter_l[0] = {
            self.regen_filter_r[0] = f64::powf(f64::from(control_freq), 3.0) * 0.4 + 0.0001;
            self.regen_filter_r[0]
        };
        self.regen_filter_l[1] = {
            self.regen_filter_r[1] = f64::powf(f64::from(control_reso), 2.0) + 0.01;
            self.regen_filter_r[1]
        };
        let mut k = f64::tan(std::f64::consts::PI * self.regen_filter_r[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.regen_filter_r[1] + k * k);
        self.regen_filter_l[2] = {
            self.regen_filter_r[2] = k / self.regen_filter_r[1] * norm;
            self.regen_filter_r[2]
        };
        self.regen_filter_l[4] = {
            self.regen_filter_r[4] = -self.regen_filter_r[2];
            self.regen_filter_r[4]
        };
        self.regen_filter_l[5] = {
            self.regen_filter_r[5] = 2.0 * (k * k - 1.0) * norm;
            self.regen_filter_r[5]
        };
        self.regen_filter_l[6] = {
            self.regen_filter_r[6] = (1.0 - k / self.regen_filter_r[1] + k * k) * norm;
            self.regen_filter_r[6]
        };
        self.out_filter_l[0] = {
            self.out_filter_r[0] = self.regen_filter_r[0];
            self.out_filter_r[0]
        };
        self.out_filter_l[1] = {
            self.out_filter_r[1] = self.regen_filter_r[1] * 1.618033988749895;
            self.out_filter_r[1]
        };
        k = f64::tan(std::f64::consts::PI * self.out_filter_r[0]);
        norm = 1.0 / (1.0 + k / self.out_filter_r[1] + k * k);
        self.out_filter_l[2] = {
            self.out_filter_r[2] = k / self.out_filter_r[1] * norm;
            self.out_filter_r[2]
        };
        self.out_filter_l[4] = {
            self.out_filter_r[4] = -self.out_filter_r[2];
            self.out_filter_r[4]
        };
        self.out_filter_l[5] = {
            self.out_filter_r[5] = 2.0 * (k * k - 1.0) * norm;
            self.out_filter_r[5]
        };
        self.out_filter_l[6] = {
            self.out_filter_r[6] = (1.0 - k / self.out_filter_r[1] + k * k) * norm;
            self.out_filter_r[6]
        };
        let vib_speed: f64 = f64::powf(f64::from(control_flutter), 5.0)
            * base_speed
            * (self.regen_filter_r[0] * 0.09 + 0.025);
        let mut wet = f64::from(control_dry_wet) * 2.0;
        let mut dry: f64 = 2.0 - wet;
        wet = wet.clamp(0.0, 1.0);
        dry = dry.clamp(0.0, 1.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut dry_sample_l: f64 = input_sample_l;
            let mut dry_sample_r: f64 = input_sample_r;
            self.cycle += 1;
            if self.cycle == cycle_end {
                let speed_l: f64 = base_speed + vib_speed * (f64::sin(self.sweep_l) + 1.0);
                let speed_r: f64 = base_speed + vib_speed * (f64::sin(self.sweep_r) + 1.0);
                self.sweep_l += 0.05 * input_sample_l * input_sample_l;
                if self.sweep_l > 6.283185307179586 {
                    self.sweep_l -= 6.283185307179586;
                }
                self.sweep_r += 0.05 * input_sample_r * input_sample_r;
                if self.sweep_r > 6.283185307179586 {
                    self.sweep_r -= 6.283185307179586;
                }
                let mut pos: i32 = f64::floor(self.delay_l) as i32;
                let mut new_sample: f64 = input_sample_l + self.d_l[pos as usize] * feedback;
                let mut temp_sample: f64 =
                    new_sample * self.regen_filter_l[2] + self.regen_filter_l[7];
                self.regen_filter_l[7] =
                    -(temp_sample * self.regen_filter_l[5]) + self.regen_filter_l[8];
                self.regen_filter_l[8] =
                    new_sample * self.regen_filter_l[4] - temp_sample * self.regen_filter_l[6];
                crate::biquad::bound_history::<16>(&mut self.regen_filter_l, 7);
                new_sample = temp_sample;
                self.delay_l -= speed_l;
                if self.delay_l < 0.0 {
                    self.delay_l += 88200.0;
                }
                let mut increment: f64 = (new_sample - self.prev_sample_l) / speed_l;
                self.d_l[pos as usize] = self.prev_sample_l;
                while f64::from(pos) != f64::floor(self.delay_l) {
                    self.d_l[pos as usize] = self.prev_sample_l;
                    self.prev_sample_l += increment;
                    pos -= 1;
                    if pos < 0 {
                        pos = i32::wrapping_add(pos, 88200);
                    }
                }
                self.prev_sample_l = new_sample;
                pos = f64::floor(self.delay_l) as i32;
                input_sample_l = self.d_l[pos as usize];
                temp_sample = input_sample_l * self.out_filter_l[2] + self.out_filter_l[7];
                self.out_filter_l[7] = -(temp_sample * self.out_filter_l[5]) + self.out_filter_l[8];
                self.out_filter_l[8] =
                    input_sample_l * self.out_filter_l[4] - temp_sample * self.out_filter_l[6];
                crate::biquad::bound_history::<16>(&mut self.out_filter_l, 7);
                input_sample_l = temp_sample;
                pos = f64::floor(self.delay_r) as i32;
                new_sample = input_sample_r + self.d_r[pos as usize] * feedback;
                temp_sample = new_sample * self.regen_filter_r[2] + self.regen_filter_r[7];
                self.regen_filter_r[7] =
                    -(temp_sample * self.regen_filter_r[5]) + self.regen_filter_r[8];
                self.regen_filter_r[8] =
                    new_sample * self.regen_filter_r[4] - temp_sample * self.regen_filter_r[6];
                crate::biquad::bound_history::<16>(&mut self.regen_filter_r, 7);
                new_sample = temp_sample;
                self.delay_r -= speed_r;
                if self.delay_r < 0.0 {
                    self.delay_r += 88200.0;
                }
                increment = (new_sample - self.prev_sample_r) / speed_r;
                self.d_r[pos as usize] = self.prev_sample_r;
                while f64::from(pos) != f64::floor(self.delay_r) {
                    self.d_r[pos as usize] = self.prev_sample_r;
                    self.prev_sample_r += increment;
                    pos -= 1;
                    if pos < 0 {
                        pos = i32::wrapping_add(pos, 88200);
                    }
                }
                self.prev_sample_r = new_sample;
                pos = f64::floor(self.delay_r) as i32;
                input_sample_r = self.d_r[pos as usize];
                temp_sample = input_sample_r * self.out_filter_r[2] + self.out_filter_r[7];
                self.out_filter_r[7] = -(temp_sample * self.out_filter_r[5]) + self.out_filter_r[8];
                self.out_filter_r[8] =
                    input_sample_r * self.out_filter_r[4] - temp_sample * self.out_filter_r[6];
                crate::biquad::bound_history::<16>(&mut self.out_filter_r, 7);
                input_sample_r = temp_sample;
                if cycle_end == 4 {
                    self.last_ref_l[0] = self.last_ref_l[4];
                    self.last_ref_l[2] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[1] = (self.last_ref_l[0] + self.last_ref_l[2]) / 2.0;
                    self.last_ref_l[3] = (self.last_ref_l[2] + input_sample_l) / 2.0;
                    self.last_ref_l[4] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[4];
                    self.last_ref_r[2] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[1] = (self.last_ref_r[0] + self.last_ref_r[2]) / 2.0;
                    self.last_ref_r[3] = (self.last_ref_r[2] + input_sample_r) / 2.0;
                    self.last_ref_r[4] = input_sample_r;
                }
                if cycle_end == 3 {
                    self.last_ref_l[0] = self.last_ref_l[3];
                    self.last_ref_l[2] =
                        (self.last_ref_l[0] + self.last_ref_l[0] + input_sample_l) / 3.0;
                    self.last_ref_l[1] =
                        (self.last_ref_l[0] + input_sample_l + input_sample_l) / 3.0;
                    self.last_ref_l[3] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[3];
                    self.last_ref_r[2] =
                        (self.last_ref_r[0] + self.last_ref_r[0] + input_sample_r) / 3.0;
                    self.last_ref_r[1] =
                        (self.last_ref_r[0] + input_sample_r + input_sample_r) / 3.0;
                    self.last_ref_r[3] = input_sample_r;
                }
                if cycle_end == 2 {
                    self.last_ref_l[0] = self.last_ref_l[2];
                    self.last_ref_l[1] = (self.last_ref_l[0] + input_sample_l) / 2.0;
                    self.last_ref_l[2] = input_sample_l;
                    self.last_ref_r[0] = self.last_ref_r[2];
                    self.last_ref_r[1] = (self.last_ref_r[0] + input_sample_r) / 2.0;
                    self.last_ref_r[2] = input_sample_r;
                }
                if cycle_end == 1 {
                    self.last_ref_l[0] = input_sample_l;
                    self.last_ref_r[0] = input_sample_r;
                }
                self.cycle = 0;
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            } else {
                input_sample_l = self.last_ref_l[self.cycle as usize];
                input_sample_r = self.last_ref_r[self.cycle as usize];
            }
            {
                let selector = cycle_end;
                let mut active = false;
                active |= selector == 4;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[7]) * 0.5;
                    self.last_ref_l[7] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[7]) * 0.5;
                    self.last_ref_r[7] = self.last_ref_r[8];
                }
                active |= selector == 3;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[6]) * 0.5;
                    self.last_ref_l[6] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[6]) * 0.5;
                    self.last_ref_r[6] = self.last_ref_r[8];
                }
                active |= selector == 2;
                if active {
                    self.last_ref_l[8] = input_sample_l;
                    input_sample_l = (input_sample_l + self.last_ref_l[5]) * 0.5;
                    self.last_ref_l[5] = self.last_ref_l[8];
                    self.last_ref_r[8] = input_sample_r;
                    input_sample_r = (input_sample_r + self.last_ref_r[5]) * 0.5;
                    self.last_ref_r[5] = self.last_ref_r[8];
                }
            }
            if wet < 1.0 {
                input_sample_l *= wet;
                input_sample_r *= wet;
            }
            if dry < 1.0 {
                dry_sample_l *= dry;
                dry_sample_r *= dry;
            }
            input_sample_l += dry_sample_l;
            input_sample_r += dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
