//! Sweeten · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Sweeten", "rsswee", &[Parameter::new("Sweeten", 0.0)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    savg: [f64; 20],
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_sweeten] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        let sweet_bits: i32 = (10.0 - f64::floor(f64::from(control_sweeten) * 10.0)) as i32;
        let mut sweet: f64 = 1.0;
        match sweet_bits {
            11 => {
                sweet = 0.00048828125;
            }
            10 => {
                sweet = 0.0009765625;
            }
            9 => {
                sweet = 0.001953125;
            }
            8 => {
                sweet = 0.00390625;
            }
            7 => {
                sweet = 0.0078125;
            }
            6 => {
                sweet = 0.015625;
            }
            5 => {
                sweet = 0.03125;
            }
            4 => {
                sweet = 0.0625;
            }
            3 => {
                sweet = 0.125;
            }
            2 => {
                sweet = 0.25;
            }
            1 => {
                sweet = 0.5;
            }
            0 => {
                sweet = 1.0;
            }
            -1 => {
                sweet = 2.0;
            }
            _ => {}
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut sweet_sample: f64 = input_sample_l;
            let mut sv: f64 = sweet_sample;
            sweet_sample = (sweet_sample + self.savg[0]) * 0.5;
            self.savg[0] = sv;
            if cycle_end > 1 {
                sv = sweet_sample;
                sweet_sample = (sweet_sample + self.savg[1]) * 0.5;
                self.savg[1] = sv;
                if cycle_end > 2 {
                    sv = sweet_sample;
                    sweet_sample = (sweet_sample + self.savg[2]) * 0.5;
                    self.savg[2] = sv;
                    if cycle_end > 3 {
                        sv = sweet_sample;
                        sweet_sample = (sweet_sample + self.savg[3]) * 0.5;
                        self.savg[3] = sv;
                    }
                }
            }
            sweet_sample = sweet_sample * sweet_sample * sweet;
            sv = sweet_sample;
            sweet_sample = (sweet_sample + self.savg[4]) * 0.5;
            self.savg[4] = sv;
            if cycle_end > 1 {
                sv = sweet_sample;
                sweet_sample = (sweet_sample + self.savg[5]) * 0.5;
                self.savg[5] = sv;
                if cycle_end > 2 {
                    sv = sweet_sample;
                    sweet_sample = (sweet_sample + self.savg[6]) * 0.5;
                    self.savg[6] = sv;
                    if cycle_end > 3 {
                        sv = sweet_sample;
                        sweet_sample = (sweet_sample + self.savg[7]) * 0.5;
                        self.savg[7] = sv;
                    }
                }
            }
            input_sample_l -= sweet_sample;
            sweet_sample = input_sample_r;
            sv = sweet_sample;
            sweet_sample = (sweet_sample + self.savg[8]) * 0.5;
            self.savg[8] = sv;
            if cycle_end > 1 {
                sv = sweet_sample;
                sweet_sample = (sweet_sample + self.savg[9]) * 0.5;
                self.savg[9] = sv;
                if cycle_end > 2 {
                    sv = sweet_sample;
                    sweet_sample = (sweet_sample + self.savg[10]) * 0.5;
                    self.savg[10] = sv;
                    if cycle_end > 3 {
                        sv = sweet_sample;
                        sweet_sample = (sweet_sample + self.savg[11]) * 0.5;
                        self.savg[11] = sv;
                    }
                }
            }
            sweet_sample = sweet_sample * sweet_sample * sweet;
            sv = sweet_sample;
            sweet_sample = (sweet_sample + self.savg[12]) * 0.5;
            self.savg[12] = sv;
            if cycle_end > 1 {
                sv = sweet_sample;
                sweet_sample = (sweet_sample + self.savg[13]) * 0.5;
                self.savg[13] = sv;
                if cycle_end > 2 {
                    sv = sweet_sample;
                    sweet_sample = (sweet_sample + self.savg[14]) * 0.5;
                    self.savg[14] = sv;
                    if cycle_end > 3 {
                        sv = sweet_sample;
                        sweet_sample = (sweet_sample + self.savg[15]) * 0.5;
                        self.savg[15] = sv;
                    }
                }
            }
            input_sample_r -= sweet_sample;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
