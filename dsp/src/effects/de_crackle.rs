//! DeCrackle · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeCrackle",
    "rsdcrk",
    &[
        Parameter::new("Filter", 0.5),
        Parameter::new("Window", 0.5),
        Parameter::new("Thresld", 0.5),
        Parameter::new("Surface", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const KSHORT: i32 = 1600;
#[derive(Debug)]
struct State {
    a_al: Box<[f64]>,
    a_bl: Box<[f64]>,
    a_ar: Box<[f64]>,
    a_br: Box<[f64]>,
    a_cl: Box<[f64]>,
    count: i32,
    iir_l_sample: [f64; 18],
    iir_r_sample: [f64; 18],
    iir_l_angle: [f64; 18],
    iir_r_angle: [f64; 18],
    iir_c_sample: [f64; 18],
    iir_target_l: f64,
    iir_target_r: f64,
    iir_click_l: f64,
    iir_click_r: f64,
    prev_sample_l: f64,
    prev_sample_r: f64,
    prev_out_l: f64,
    prev_out_r: f64,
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
            a_al: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_al), 0.0, 1605),
            a_bl: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_bl), 0.0, 1605),
            a_ar: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_ar), 0.0, 1605),
            a_br: crate::buffer(old.as_deref_mut().map(|s| &mut s.a_br), 0.0, 1605),
            a_cl: crate::buffer(old.map(|s| &mut s.a_cl), 0.0, 1605),
            count: 1,
            iir_l_sample: [0.0; 18],
            iir_r_sample: [0.0; 18],
            iir_l_angle: [0.0; 18],
            iir_r_angle: [0.0; 18],
            iir_c_sample: [0.0; 18],
            iir_target_l: 0.0,
            iir_target_r: 0.0,
            iir_click_l: 0.0,
            iir_click_r: 0.0,
            prev_sample_l: 0.0,
            prev_sample_r: 0.0,
            prev_out_l: 0.0,
            prev_out_r: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_filter, control_window, control_thresld, control_surface, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let offset: i32 = (overallscale * 1.1) as i32;
        let max_height: f64 = 1.0 * overallscale;
        let filter_out = f64::powf(f64::from(control_filter) * 0.618 + 0.1, 2.0) / overallscale;
        let filter_ref: f64 =
            f64::powf((1.0 - f64::from(control_window)) * 0.618 + 0.1, 2.0) / overallscale;
        let iir_cut = f64::powf(1.0 - f64::from(control_window), 2.0) * 0.2 / overallscale;
        let mut adj_delay: i32 =
            (f64::from((f64::from(control_window) * (f64::from(KSHORT / 8) * overallscale)) as i32)
                - 2.0) as i32;
        if adj_delay > KSHORT - 1 {
            adj_delay = KSHORT - 1;
        }
        let half_trig: i32 = (f64::min(0.5 + f64::powf(f64::from(control_window), 3.0), 0.999)
            * f64::from(adj_delay)) as i32;
        let half_raw: i32 = (0.5 * f64::from(adj_delay)) as i32;
        let half_bez: i32 = (0.5 * f64::from(adj_delay)) as i32;
        let threshold = f64::powf(f64::from(control_thresld) * 0.618, 2.0) - 0.1;
        let surface: f64 = (1.0 - f64::powf(1.0 - f64::from(control_surface), 3.0)) * 0.9;
        let wet = f64::from(control_dry_wet);

        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;

            self.prev_sample_l = dry_sample_l;

            self.prev_sample_r = dry_sample_r;

            let mut bez_l: f64 = dry_sample_l;
            for x in 0i32..6 {
                self.iir_l_angle[x as usize] = self.iir_l_angle[x as usize] * (1.0 - filter_out)
                    + (bez_l - self.iir_l_sample[x as usize]) * filter_out;
                bez_l = (self.iir_l_sample[x as usize] + self.iir_l_angle[x as usize] * filter_out)
                    * (1.0 - filter_out)
                    + bez_l * filter_out;
                self.iir_l_sample[x as usize] = (self.iir_l_sample[x as usize]
                    + self.iir_l_angle[x as usize] * filter_out)
                    * (1.0 - filter_out)
                    + bez_l * filter_out;
            }
            let mut bez_r: f64 = dry_sample_r;
            for x in 0i32..6 {
                self.iir_r_angle[x as usize] = self.iir_r_angle[x as usize] * (1.0 - filter_out)
                    + (bez_r - self.iir_r_sample[x as usize]) * filter_out;
                bez_r = (self.iir_r_sample[x as usize] + self.iir_r_angle[x as usize] * filter_out)
                    * (1.0 - filter_out)
                    + bez_r * filter_out;
                self.iir_r_sample[x as usize] = (self.iir_r_sample[x as usize]
                    + self.iir_r_angle[x as usize] * filter_out)
                    * (1.0 - filter_out)
                    + bez_r * filter_out;
            }
            let mut rect = f64::abs(dry_sample_l * dry_sample_r * 64.0);
            for x in 0i32..6 {
                rect = f64::abs(
                    self.iir_c_sample[x as usize] * (1.0 - filter_ref) + rect * filter_ref,
                );
                self.iir_c_sample[x as usize] =
                    self.iir_c_sample[x as usize] * (1.0 - filter_ref) + rect * filter_ref;
            }
            self.a_al[self.count as usize] = dry_sample_l;
            self.a_ar[self.count as usize] = dry_sample_r;
            self.a_bl[self.count as usize] = bez_l;
            self.a_br[self.count as usize] = bez_r;
            self.a_cl[self.count as usize] = rect;
            self.count += 1;
            if self.count < 0 || self.count > adj_delay {
                self.count = 0;
            }
            let near: f64 = rect;
            let far: f64 = self.a_cl[(self.count
                - (if self.count > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let prev_l: f64 = self.a_al[(self.count + half_raw + offset
                - (if self.count + half_raw + offset > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let prev_r: f64 = self.a_ar[(self.count + half_raw + offset
                - (if self.count + half_raw + offset > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let out_l: f64 = self.a_al[(self.count + half_raw
                - (if self.count + half_raw > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let out_r: f64 = self.a_ar[(self.count + half_raw
                - (if self.count + half_raw > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let out_bez_l: f64 = self.a_bl[(self.count + half_bez
                - (if self.count + half_bez > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let out_bez_r: f64 = self.a_br[(self.count + half_bez
                - (if self.count + half_bez > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let trig_l: f64 = self.a_al[(self.count + half_trig
                - (if self.count + half_trig > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let trig_r: f64 = self.a_ar[(self.count + half_trig
                - (if self.count + half_trig > adj_delay {
                    adj_delay + 1
                } else {
                    0
                })) as usize];
            let de_click_l: f64 = f64::powf(
                f64::max(f64::abs(trig_l) - threshold - f64::max(near, far), 0.0) * 16.0,
                3.0,
            );
            let de_click_r: f64 = f64::powf(
                f64::max(f64::abs(trig_r) - threshold - f64::max(near, far), 0.0) * 16.0,
                3.0,
            );
            self.iir_target_l = f64::max(self.iir_target_l - iir_cut, 0.0);
            self.iir_target_r = f64::max(self.iir_target_r - iir_cut, 0.0);
            if de_click_l > self.iir_target_l {
                self.iir_target_l = f64::min(de_click_l, max_height);
            }
            if de_click_r > self.iir_target_r {
                self.iir_target_r = f64::min(de_click_r, max_height);
            }
            if de_click_r * 0.618 > self.iir_target_l {
                self.iir_target_l = f64::min(de_click_r * 0.618, max_height);
            }
            if de_click_l * 0.618 > self.iir_target_r {
                self.iir_target_r = f64::min(de_click_l * 0.618, max_height);
            }
            self.iir_click_l = f64::min(self.iir_click_l + iir_cut, self.iir_target_l);
            self.iir_click_r = f64::min(self.iir_click_r + iir_cut, self.iir_target_r);
            input_sample_l = out_bez_l * f64::min(self.iir_click_l, 1.0)
                + out_l * (1.0 - f64::min(self.iir_click_l, 1.0));
            input_sample_r = out_bez_r * f64::min(self.iir_click_r, 1.0)
                + out_r * (1.0 - f64::min(self.iir_click_r, 1.0));
            if wet < 1.0 && wet > 0.0 {
                input_sample_l = input_sample_l * wet + out_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + out_r * (1.0 - wet);
            }
            if wet == 0.0 {
                input_sample_l = out_l - input_sample_l;
                input_sample_r = out_r - input_sample_r;
            }
            let record_volume: f64 =
                f64::max(f64::max(near, far), f64::max(prev_l, prev_r)) + 0.001;
            let surface_l: f64 = f64::sin(f64::min(
                f64::abs(out_l - prev_l) / record_volume * surface,
                3.14159265358979,
            )) * 0.5;
            let surface_r: f64 = f64::sin(f64::min(
                f64::abs(out_r - prev_r) / record_volume * surface,
                3.14159265358979,
            )) * 0.5;
            let gate_on_audio: f64 = f64::max(surface - record_volume * surface * 4.0, 0.0);
            if surface > 0.0 && wet > 0.0 {
                input_sample_l = self.prev_out_l * surface_l + input_sample_l * (1.0 - surface_l);
                input_sample_r = self.prev_out_r * surface_r + input_sample_r * (1.0 - surface_r);
                input_sample_l =
                    self.prev_out_l * gate_on_audio + input_sample_l * (1.0 - gate_on_audio);
                input_sample_r =
                    self.prev_out_r * gate_on_audio + input_sample_r * (1.0 - gate_on_audio);
                self.prev_out_l =
                    self.prev_out_l * gate_on_audio + input_sample_l * (1.0 - gate_on_audio);
                self.prev_out_r =
                    self.prev_out_r * gate_on_audio + input_sample_r * (1.0 - gate_on_audio);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
