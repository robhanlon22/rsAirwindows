//! Podcast · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Podcast",
    "rspodc",
    &[Parameter::new("Boost", 0.5), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    c1_l: f64,
    c2_l: f64,
    c3_l: f64,
    c4_l: f64,
    c5_l: f64,
    c1_r: f64,
    c2_r: f64,
    c3_r: f64,
    c4_r: f64,
    c5_r: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            c1_l: 2.0,
            c2_l: 2.0,
            c3_l: 2.0,
            c4_l: 2.0,
            c5_l: 2.0,
            c1_r: 2.0,
            c2_r: 2.0,
            c3_r: 2.0,
            c4_r: 2.0,
            c5_r: 2.0,
        }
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
        let &[control_boost, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let compress: f64 = 1.0 + f64::powf(f64::from(control_boost), 2.0);
        let wet = f64::from(control_dry_wet);
        let mut speed1: f64 = 64.0 / f64::powf(compress, 2.0);
        speed1 *= overallscale;
        let speed2: f64 = speed1 * 1.4;
        let speed3: f64 = speed2 * 1.5;
        let speed4: f64 = speed3 * 1.6;
        let speed5: f64 = speed4 * 1.7;
        let mut trigger: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= self.c1_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c1_l += trigger / speed5;
            if self.c1_l > compress {
                self.c1_l = compress;
            }
            input_sample_r *= self.c1_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c1_r += trigger / speed5;
            if self.c1_r > compress {
                self.c1_r = compress;
            }
            input_sample_l *= self.c2_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c2_l += trigger / speed4;
            if self.c2_l > compress {
                self.c2_l = compress;
            }
            input_sample_r *= self.c2_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c2_r += trigger / speed4;
            if self.c2_r > compress {
                self.c2_r = compress;
            }
            input_sample_l *= self.c3_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c3_l += trigger / speed3;
            if self.c3_l > compress {
                self.c3_l = compress;
            }
            input_sample_r *= self.c3_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c3_r += trigger / speed3;
            if self.c3_r > compress {
                self.c3_r = compress;
            }
            input_sample_l *= self.c4_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c4_l += trigger / speed2;
            if self.c4_l > compress {
                self.c4_l = compress;
            }
            input_sample_r *= self.c4_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c4_r += trigger / speed2;
            if self.c4_r > compress {
                self.c4_r = compress;
            }
            input_sample_l *= self.c5_l;
            trigger = f64::abs(input_sample_l) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c5_l += trigger / speed1;
            if self.c5_l > compress {
                self.c5_l = compress;
            }
            input_sample_r *= self.c5_r;
            trigger = f64::abs(input_sample_r) * 4.7;
            if trigger > 4.7 {
                trigger = 4.7;
            }
            trigger = f64::sin(trigger);
            if trigger < 0.0 {
                trigger *= 8.0;
            }
            if trigger < -4.2 {
                trigger = -4.2;
            }
            self.c5_r += trigger / speed1;
            if self.c5_r > compress {
                self.c5_r = compress;
            }
            if compress > 1.0 {
                input_sample_l /= compress;
                input_sample_r /= compress;
            }
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            input_sample_l = input_sample_l.clamp(-0.999, 0.999);
            input_sample_r = input_sample_r.clamp(-0.999, 0.999);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
