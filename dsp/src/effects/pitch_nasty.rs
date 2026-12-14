//! PitchNasty · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PitchNasty",
    "rspitn",
    &[
        Parameter::new("Note", 0.0).curve(|x| (x * 24.0).trunc() - 12.0),
        Parameter::new("Bend", 0.0).linear(-12.0, 12.0),
        Parameter::new("Grind", 0.25).curve(|x| (x * 72.0).trunc() - 36.0),
        Parameter::new("Feedbck", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    in_count: i32,
    out_count: f64,
    switch_transition: bool,
    switch_amount_l: f64,
    switch_amount_r: f64,
    feedback_sample_l: f64,
    feedback_sample_r: f64,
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
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 10002),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 10002),
            in_count: 1,
            out_count: 1.0,
            switch_transition: false,
            switch_amount_l: 0.0,
            switch_amount_r: 0.0,
            feedback_sample_l: 0.0,
            feedback_sample_r: 0.0,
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
        let &[control_note, control_bend, control_grind, control_feedbck, control_output, control_dry_wet] =
            params;
        let note: f64 = f64::from((control_note * 24.0f32) as i32 - 12);
        let bend = f64::from(control_bend) * 24.0 - 12.0;
        let speed = f64::powf(2.0, note / 12.0) * f64::powf(2.0, bend / 12.0);
        let grind_ref: f64 = 1.0 / 261.6 * sample_rate;
        let grind_note = f64::powf(2.0, f64::from((control_grind * 72.0f32) as i32 - 36) / 12.0);
        let mut width: f64 = grind_ref / grind_note;
        if width > 9990.0 {
            width = 9990.0;
        }
        let feedback = f64::from(control_feedbck);
        let trim = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l += self.feedback_sample_l * feedback;
            input_sample_r += self.feedback_sample_r * feedback;
            if f64::abs(self.feedback_sample_l) > 1.0 {
                input_sample_l /= f64::abs(self.feedback_sample_l);
            }
            if f64::abs(self.feedback_sample_r) > 1.0 {
                input_sample_r /= f64::abs(self.feedback_sample_r);
            }
            self.d_l[self.in_count as usize] = input_sample_l;
            self.d_r[self.in_count as usize] = input_sample_r;
            self.in_count += 1;
            self.out_count += speed;
            if self.out_count > f64::from(self.in_count) && self.switch_transition {
                self.switch_amount_l = 1.0;
                self.switch_amount_r = 1.0;
                self.switch_transition = false;
            }
            if f64::from(self.in_count) > width {
                self.in_count = (f64::from(self.in_count) - (width)) as i32;
            }
            if self.out_count > width {
                self.out_count -= width;
                self.switch_transition = true;
            }
            let count: i32 = f64::floor(self.out_count) as i32;
            let array_width: i32 = f64::floor(width) as i32;
            input_sample_l = self.d_l[(count
                - (if count > array_width {
                    array_width + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (self.out_count - f64::floor(self.out_count)));
            input_sample_l += self.d_l[(count + 1
                - (if count + 1 > array_width {
                    array_width + 1
                } else {
                    0
                })) as usize]
                * (self.out_count - f64::floor(self.out_count));
            input_sample_r = self.d_r[(count
                - (if count > array_width {
                    array_width + 1
                } else {
                    0
                })) as usize]
                * (1.0 - (self.out_count - f64::floor(self.out_count)));
            input_sample_r += self.d_r[(count + 1
                - (if count + 1 > array_width {
                    array_width + 1
                } else {
                    0
                })) as usize]
                * (self.out_count - f64::floor(self.out_count));
            if self.switch_amount_l
                > f64::abs(input_sample_l - self.d_l[self.in_count as usize]) * 2.0
            {
                self.switch_amount_l = self.switch_amount_l * 0.5
                    + f64::abs(input_sample_l - self.d_l[self.in_count as usize]);
            }
            if self.switch_amount_r
                > f64::abs(input_sample_r - self.d_r[self.in_count as usize]) * 2.0
            {
                self.switch_amount_r = self.switch_amount_r * 0.5
                    + f64::abs(input_sample_r - self.d_r[self.in_count as usize]);
            }
            input_sample_l = self.d_l[self.in_count as usize] * self.switch_amount_l
                + input_sample_l * (1.0 - self.switch_amount_l);
            input_sample_r = self.d_r[self.in_count as usize] * self.switch_amount_r
                + input_sample_r * (1.0 - self.switch_amount_r);
            self.feedback_sample_l = input_sample_l;
            self.feedback_sample_r = input_sample_r;
            if trim != 1.0 {
                input_sample_l *= trim;
                input_sample_r *= trim;
            }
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
