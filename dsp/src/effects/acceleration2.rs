//! Acceleration2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Acceleration2",
    "rsacem",
    &[
        Parameter::new("Limit", 0.32),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    last_sample_l: f64,
    s_l: [f64; 34],
    m1_l: f64,
    m2_l: f64,
    last_sample_r: f64,
    s_r: [f64; 34],
    m1_r: f64,
    m2_r: f64,
    biquad_a: [f64; 11],
    biquad_b: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            last_sample_l: 0.0,
            s_l: [0.0; 34],
            m1_l: 0.0,
            m2_l: 0.0,
            last_sample_r: 0.0,
            s_r: [0.0; 34],
            m1_r: 0.0,
            m2_r: 0.0,
            biquad_a: [0.0; 11],
            biquad_b: [0.0; 11],
            noise: crate::noise::Stereo::default(),
        };
        state.last_sample_l = state.last_sample_r;
        {
            let mut count: i32 = 0;
            while count < 33 {
                state.s_l[count as usize] = {
                    state.s_r[count as usize] = 0.0;
                    state.s_r[count as usize]
                };
                count += 1;
            }
        }
        state.m2_r = 0.0;
        state.m1_r = 0.0;
        state.m2_l = 0.0;
        state.m1_l = state.m2_l;
        state
    }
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
        let &[control_limit, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let intensity = f64::powf(f64::from(control_limit), 3.0) * 32.0;
        let wet = f64::from(control_dry_wet);
        let mut spacing: i32 = (1.73 * overallscale) as i32 + 1;
        if spacing > 16 {
            spacing = 16;
        }
        self.biquad_a[0] =
            20000.0 * (1.0 - f64::from(control_limit) * 0.6180339887498949) / sample_rate;
        self.biquad_b[0] = 20000.0 / sample_rate;
        self.biquad_a[1] = 0.7071;
        self.biquad_b[1] = 0.7071;
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_a[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_a[1] + k * k);
        self.biquad_a[2] = k * k * norm;
        self.biquad_a[3] = 2.0 * self.biquad_a[2];
        self.biquad_a[4] = self.biquad_a[2];
        self.biquad_a[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_a[6] = (1.0 - k / self.biquad_a[1] + k * k) * norm;
        k = f64::tan(std::f64::consts::PI * self.biquad_b[0]);
        norm = 1.0 / (1.0 + k / self.biquad_b[1] + k * k);
        self.biquad_b[2] = k * k * norm;
        self.biquad_b[3] = 2.0 * self.biquad_b[2];
        self.biquad_b[4] = self.biquad_b[2];
        self.biquad_b[5] = 2.0 * (k * k - 1.0) * norm;
        self.biquad_b[6] = (1.0 - k / self.biquad_b[1] + k * k) * norm;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut temp_sample: f64 = input_sample_l * self.biquad_a[2] + self.biquad_a[7];
            self.biquad_a[7] = input_sample_l * self.biquad_a[3] - temp_sample * self.biquad_a[5]
                + self.biquad_a[8];
            self.biquad_a[8] = input_sample_l * self.biquad_a[4] - temp_sample * self.biquad_a[6];
            let smooth_l: f64 = temp_sample;
            temp_sample = input_sample_r * self.biquad_a[2] + self.biquad_a[9];
            self.biquad_a[9] = input_sample_r * self.biquad_a[3] - temp_sample * self.biquad_a[5]
                + self.biquad_a[10];
            self.biquad_a[10] = input_sample_r * self.biquad_a[4] - temp_sample * self.biquad_a[6];
            let smooth_r: f64 = temp_sample;
            {
                let mut count: i32 = i32::wrapping_mul(spacing, 2);
                while count >= 0 {
                    self.s_l[(count + 1) as usize] = self.s_l[count as usize];
                    self.s_r[(count + 1) as usize] = self.s_r[count as usize];
                    count -= 1;
                }
            }
            self.s_l[0] = input_sample_l;
            self.s_r[0] = input_sample_r;
            self.m1_l = (self.s_l[0] - self.s_l[spacing as usize])
                * f64::abs(self.s_l[0] - self.s_l[spacing as usize]);
            self.m2_l = (self.s_l[spacing as usize]
                - self.s_l[i32::wrapping_mul(spacing, 2) as usize])
                * f64::abs(
                    self.s_l[spacing as usize] - self.s_l[i32::wrapping_mul(spacing, 2) as usize],
                );
            let mut sense_l: f64 = intensity * intensity * f64::abs(self.m1_l - self.m2_l);
            if sense_l > 1.0 {
                sense_l = 1.0;
            }
            input_sample_l = input_sample_l * (1.0 - sense_l) + smooth_l * sense_l;
            self.m1_r = (self.s_r[0] - self.s_r[spacing as usize])
                * f64::abs(self.s_r[0] - self.s_r[spacing as usize]);
            self.m2_r = (self.s_r[spacing as usize]
                - self.s_r[i32::wrapping_mul(spacing, 2) as usize])
                * f64::abs(
                    self.s_r[spacing as usize] - self.s_r[i32::wrapping_mul(spacing, 2) as usize],
                );
            let mut sense_r: f64 = intensity * intensity * f64::abs(self.m1_r - self.m2_r);
            if sense_r > 1.0 {
                sense_r = 1.0;
            }
            input_sample_r = input_sample_r * (1.0 - sense_r) + smooth_r * sense_r;
            temp_sample = input_sample_l * self.biquad_b[2] + self.biquad_b[7];
            self.biquad_b[7] = input_sample_l * self.biquad_b[3] - temp_sample * self.biquad_b[5]
                + self.biquad_b[8];
            self.biquad_b[8] = input_sample_l * self.biquad_b[4] - temp_sample * self.biquad_b[6];
            input_sample_l = temp_sample;
            temp_sample = input_sample_r * self.biquad_b[2] + self.biquad_b[9];
            self.biquad_b[9] = input_sample_r * self.biquad_b[3] - temp_sample * self.biquad_b[5]
                + self.biquad_b[10];
            self.biquad_b[10] = input_sample_r * self.biquad_b[4] - temp_sample * self.biquad_b[6];
            input_sample_r = temp_sample;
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
