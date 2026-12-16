//! Hombre · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

#[derive(Debug)]
struct State {
    p_l: Box<[f64]>,
    p_r: Box<[f64]>,
    slide: f64,
    gcount: i32,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            p_l: vec![0.0; 4001].into_boxed_slice(),
            p_r: vec![0.0; 4001].into_boxed_slice(),
            slide: 0.421,
            gcount: 0,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.p_l.fill(0.0);
        self.p_r.fill(0.0);
        self.slide = 0.421;
        self.gcount = 0;
        self.noise = noise::Stereo::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_voicing, control_intensity] = params;
        let overallscale = math::scale(sample_rate);
        let target = f64::from(control_voicing);
        let mut offset_a: f64;
        let mut offset_b: f64;
        let width_a: i32 = (1.0 * overallscale) as i32;
        let width_b: i32 = (7.0 * overallscale) as i32;
        let wet = f64::from(control_intensity);
        let mut total_l: f64;
        let mut total_r: f64;
        let mut count: i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            self.slide = self.slide * 0.9997 + target * 0.0003;
            offset_a = f64::powf(self.slide, 2.0) * 77.0 + 3.2;
            offset_b = 3.85 * offset_a + 41.0;
            offset_a *= overallscale;
            offset_b *= overallscale;
            if self.gcount < 1 || self.gcount > 2000 {
                self.gcount = 2000;
            }
            count = self.gcount;
            self.p_l[(count + 2000) as usize] = {
                self.p_l[count as usize] = input_sample_l;
                self.p_l[count as usize]
            };
            self.p_r[(count + 2000) as usize] = {
                self.p_r[count as usize] = input_sample_r;
                self.p_r[count as usize]
            };
            count = (f64::from(self.gcount) + f64::floor(offset_a)) as i32;
            total_l = self.p_l[count as usize] * 0.391;
            total_l += self.p_l[(count + width_a) as usize];
            total_l += self.p_l[(count + width_a + width_a) as usize] * 0.391;
            total_r = self.p_r[count as usize] * 0.391;
            total_r += self.p_r[(count + width_a) as usize];
            total_r += self.p_r[(count + width_a + width_a) as usize] * 0.391;
            input_sample_l += total_l * 0.274;
            input_sample_r += total_r * 0.274;
            count = (f64::from(self.gcount) + f64::floor(offset_b)) as i32;
            total_l = self.p_l[count as usize] * 0.918;
            total_l += self.p_l[(count + width_b) as usize];
            total_l += self.p_l[(count + width_b + width_b) as usize] * 0.918;
            total_r = self.p_r[count as usize] * 0.918;
            total_r += self.p_r[(count + width_b) as usize];
            total_r += self.p_r[(count + width_b + width_b) as usize] * 0.918;
            input_sample_l -= total_l * 0.629;
            input_sample_r -= total_r * 0.629;
            input_sample_l /= 4.0;
            input_sample_r /= 4.0;
            self.gcount -= 1;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
