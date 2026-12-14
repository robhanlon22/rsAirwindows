//! BrassRider · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BrassRider",
    "rsbrsr",
    &[
        Parameter::new("Thresh", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    d: Box<[f64]>,
    e: Box<[f64]>,
    high_iirl: f64,
    slew_iirl: f64,
    high_iir2_l: f64,
    slew_iir2_l: f64,
    high_iirr: f64,
    slew_iirr: f64,
    high_iir2_r: f64,
    slew_iir2_r: f64,
    control: f64,
    clamp: f64,
    last_sample_l: f64,
    last_sample_r: f64,
    gcount: i32,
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
            d: crate::buffer(old.as_deref_mut().map(|s| &mut s.d), 0.0, 80002),
            e: crate::buffer(old.map(|s| &mut s.e), 0.0, 80002),
            high_iirl: 0.0,
            slew_iirl: 0.0,
            high_iir2_l: 0.0,
            slew_iir2_l: 0.0,
            high_iirr: 0.0,
            slew_iirr: 0.0,
            high_iir2_r: 0.0,
            slew_iir2_r: 0.0,
            control: 0.0,
            clamp: 0.0,
            last_sample_l: 0.0,
            last_sample_r: 0.0,
            gcount: 0,
            noise: crate::noise::Stereo::default(),
        }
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
        let &[control_thresh, control_dry_wet] = params;
        let limit_out: f64 = f64::from(control_thresh * 16.0f32);
        let offset_a: i32 = 13500;
        let offset_b: i32 = 16700;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= limit_out;
            self.high_iirl *= 0.5;
            self.high_iirl += input_sample_l * 0.5;
            input_sample_l -= self.high_iirl;
            self.high_iir2_l *= 0.5;
            self.high_iir2_l += input_sample_l * 0.5;
            input_sample_l -= self.high_iir2_l;
            let mut slew_sample_l = f64::abs(input_sample_l - self.last_sample_l);
            self.last_sample_l = input_sample_l;
            slew_sample_l /= f64::abs(input_sample_l * self.last_sample_l) + 0.2;
            self.slew_iirl *= 0.5;
            self.slew_iirl += slew_sample_l * 0.5;
            slew_sample_l = f64::abs(slew_sample_l - self.slew_iirl);
            self.slew_iir2_l *= 0.5;
            self.slew_iir2_l += slew_sample_l * 0.5;
            slew_sample_l = f64::abs(slew_sample_l - self.slew_iir2_l);
            let mut bridgerectifier: f64 = slew_sample_l;
            if bridgerectifier > 3.1415 {
                bridgerectifier = 0.0;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if self.gcount < 0 || self.gcount > 40000 {
                self.gcount = 40000;
            }
            self.d[(self.gcount + 40000) as usize] = {
                self.d[self.gcount as usize] = bridgerectifier;
                self.d[self.gcount as usize]
            };
            self.control += self.d[self.gcount as usize] / f64::from(offset_a + 1);
            self.control -= self.d[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            let mut ramp: f64 = self.control * self.control * 16.0;
            self.e[(self.gcount + 40000) as usize] = {
                self.e[self.gcount as usize] = ramp;
                self.e[self.gcount as usize]
            };
            self.clamp += self.e[self.gcount as usize] / f64::from(offset_b + 1);
            self.clamp -= self.e[(self.gcount + offset_b) as usize] / f64::from(offset_b);
            if self.clamp > wet * 8.0 {
                self.clamp = wet * 8.0;
            }
            self.gcount -= 1;
            input_sample_r *= limit_out;
            self.high_iirr *= 0.5;
            self.high_iirr += input_sample_r * 0.5;
            input_sample_r -= self.high_iirr;
            self.high_iir2_r *= 0.5;
            self.high_iir2_r += input_sample_r * 0.5;
            input_sample_r -= self.high_iir2_r;
            let mut slew_sample_r = f64::abs(input_sample_r - self.last_sample_r);
            self.last_sample_r = input_sample_r;
            slew_sample_r /= f64::abs(input_sample_r * self.last_sample_r) + 0.2;
            self.slew_iirr *= 0.5;
            self.slew_iirr += slew_sample_r * 0.5;
            slew_sample_r = f64::abs(slew_sample_r - self.slew_iirr);
            self.slew_iir2_r *= 0.5;
            self.slew_iir2_r += slew_sample_r * 0.5;
            slew_sample_r = f64::abs(slew_sample_r - self.slew_iir2_r);
            bridgerectifier = slew_sample_r;
            if bridgerectifier > 3.1415 {
                bridgerectifier = 0.0;
            }
            bridgerectifier = f64::sin(bridgerectifier);
            if self.gcount < 0 || self.gcount > 40000 {
                self.gcount = 40000;
            }
            self.d[(self.gcount + 40000) as usize] = {
                self.d[self.gcount as usize] = bridgerectifier;
                self.d[self.gcount as usize]
            };
            self.control += self.d[self.gcount as usize] / f64::from(offset_a + 1);
            self.control -= self.d[(self.gcount + offset_a) as usize] / f64::from(offset_a);
            ramp = self.control * self.control * 16.0;
            self.e[(self.gcount + 40000) as usize] = {
                self.e[self.gcount as usize] = ramp;
                self.e[self.gcount as usize]
            };
            self.clamp += self.e[self.gcount as usize] / f64::from(offset_b + 1);
            self.clamp -= self.e[(self.gcount + offset_b) as usize] / f64::from(offset_b);
            if self.clamp > wet * 8.0 {
                self.clamp = wet * 8.0;
            }
            self.gcount -= 1;
            input_sample_l = dry_sample_l * (1.0 - wet) + dry_sample_l * self.clamp * wet * 16.0;
            input_sample_r = dry_sample_r * (1.0 - wet) + dry_sample_r * self.clamp * wet * 16.0;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
