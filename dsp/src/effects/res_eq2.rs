//! ResEQ2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ResEQ2",
    "rsresp",
    &[Parameter::new("MSweep", 0.5), Parameter::new("MBoost", 0.0)],
);

#[derive(Debug)]
struct State {
    mpk_l: Box<[f64]>,
    mpk_r: Box<[f64]>,
    f: [f64; 66],
    prevfreq_m_peak: f64,
    prevamount_m_peak: f64,
    mpc: i32,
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
            mpk_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.mpk_l), 0.0, 2005),
            mpk_r: crate::buffer(old.map(|s| &mut s.mpk_r), 0.0, 2005),
            f: [0.0; 66],
            prevfreq_m_peak: -1.0,
            prevamount_m_peak: -1.0,
            mpc: 1,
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
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_m_sweep, control_m_boost] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut cycle_end: i32 = f64::floor(overallscale) as i32;
        cycle_end = cycle_end.clamp(1, 4);
        let freq_m_peak = f64::powf(f64::from(control_m_sweep) + 0.15, 3.0);
        let amount_m_peak = f64::powf(f64::from(control_m_boost), 2.0);
        let max_m_peak: i32 = (amount_m_peak * 63.0 + 1.0) as i32;
        if freq_m_peak != self.prevfreq_m_peak || amount_m_peak != self.prevamount_m_peak {
            {
                let mut x: i32 = 0;
                while x < max_m_peak {
                    if f64::from(x) * freq_m_peak < 0.7853981633974483 {
                        self.f[x as usize] = f64::sin(f64::from(x) * freq_m_peak * 4.0)
                            * freq_m_peak
                            * f64::sin(
                                f64::from(max_m_peak - x) / f64::from(max_m_peak)
                                    * std::f64::consts::FRAC_PI_2,
                            );
                    } else {
                        self.f[x as usize] = f64::cos(f64::from(x) * freq_m_peak)
                            * freq_m_peak
                            * f64::sin(
                                f64::from(max_m_peak - x) / f64::from(max_m_peak)
                                    * std::f64::consts::FRAC_PI_2,
                            );
                    }
                    x += 1;
                }
            }
            self.prevfreq_m_peak = freq_m_peak;
            self.prevamount_m_peak = amount_m_peak;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.mpc += 1;
            if self.mpc < 1 || self.mpc > 2001 {
                self.mpc = 1;
            }
            self.mpk_l[self.mpc as usize] = input_sample_l;
            self.mpk_r[self.mpc as usize] = input_sample_r;
            let mut mid_m_peak_l: f64 = 0.0;
            let mut mid_m_peak_r: f64 = 0.0;
            {
                let mut x: i32 = 0;
                while x < max_m_peak {
                    let mut y: i32 = i32::wrapping_mul(x, cycle_end);
                    match cycle_end {
                        1 => {
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize];
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize];
                        }
                        2 => {
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.5;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.5;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.5;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.5;
                        }
                        3 => {
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.333;
                        }
                        4 => {
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            y -= 1;
                            mid_m_peak_l += self.mpk_l[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                            mid_m_peak_r += self.mpk_r[(self.mpc - y
                                + (if self.mpc - y < 1 { 2001 } else { 0 }))
                                as usize]
                                * self.f[x as usize]
                                * 0.25;
                        }
                        _ => {}
                    }
                    x += 1;
                }
            }
            input_sample_l = mid_m_peak_l * amount_m_peak
                + (if 1.5 - amount_m_peak > 1.0 {
                    input_sample_l
                } else {
                    input_sample_l * (1.5 - amount_m_peak)
                });
            input_sample_r = mid_m_peak_r * amount_m_peak
                + (if 1.5 - amount_m_peak > 1.0 {
                    input_sample_r
                } else {
                    input_sample_r * (1.5 - amount_m_peak)
                });
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
