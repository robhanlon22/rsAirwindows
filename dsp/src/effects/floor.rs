//! Floor · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Floor",
    "rsflor",
    &[
        Parameter::new("Floor", 0.0),
        Parameter::new("Drive", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_sample1_al: f64,
    iir_sample1_bl: f64,
    iir_sample1_cl: f64,
    iir_sample1_dl: f64,
    iir_sample1_el: f64,
    iir_sample1_ar: f64,
    iir_sample1_br: f64,
    iir_sample1_cr: f64,
    iir_sample1_dr: f64,
    iir_sample1_er: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_floor, control_drive, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let setting = f64::powf(f64::from(control_floor), 2.0);
        let mut iir_amount: f64 = setting / 4.0 / overallscale;
        let mut tight: f64 = -1.0;
        let gaintrim: f64 = 1.0 + setting / 4.0;
        let mut offset: f64;
        let mut lows: f64;
        let density = f64::from(control_drive);
        let mut bridgerectifier: f64;
        let mut temp: f64;
        iir_amount += iir_amount * tight * tight;
        tight /= 3.0;
        iir_amount = iir_amount.clamp(0.0, 1.0);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_l) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_l)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_al = self.iir_sample1_al * (1.0 - offset * iir_amount)
                + input_sample_l * (offset * iir_amount);
            lows = self.iir_sample1_al;
            input_sample_l -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_l += lows;
            input_sample_l *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_l) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_l)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_bl = self.iir_sample1_bl * (1.0 - offset * iir_amount)
                + input_sample_l * (offset * iir_amount);
            lows = self.iir_sample1_bl;
            input_sample_l -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_l += lows;
            input_sample_l *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_l) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_l)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_cl = self.iir_sample1_cl * (1.0 - offset * iir_amount)
                + input_sample_l * (offset * iir_amount);
            lows = self.iir_sample1_cl;
            input_sample_l -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_l += lows;
            input_sample_l *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_l) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_l)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_dl = self.iir_sample1_dl * (1.0 - offset * iir_amount)
                + input_sample_l * (offset * iir_amount);
            lows = self.iir_sample1_dl;
            input_sample_l -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_l += lows;
            input_sample_l *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_l) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_l)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_el = self.iir_sample1_el * (1.0 - offset * iir_amount)
                + input_sample_l * (offset * iir_amount);
            lows = self.iir_sample1_el;
            input_sample_l -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_l += lows;
            input_sample_l *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_r) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_r)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_ar = self.iir_sample1_ar * (1.0 - offset * iir_amount)
                + input_sample_r * (offset * iir_amount);
            lows = self.iir_sample1_ar;
            input_sample_r -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_r += lows;
            input_sample_r *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_r) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_r)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_br = self.iir_sample1_br * (1.0 - offset * iir_amount)
                + input_sample_r * (offset * iir_amount);
            lows = self.iir_sample1_br;
            input_sample_r -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_r += lows;
            input_sample_r *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_r) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_r)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_cr = self.iir_sample1_cr * (1.0 - offset * iir_amount)
                + input_sample_r * (offset * iir_amount);
            lows = self.iir_sample1_cr;
            input_sample_r -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_r += lows;
            input_sample_r *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_r) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_r)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_dr = self.iir_sample1_dr * (1.0 - offset * iir_amount)
                + input_sample_r * (offset * iir_amount);
            lows = self.iir_sample1_dr;
            input_sample_r -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_r += lows;
            input_sample_r *= gaintrim;
            if tight > 0.0 {
                offset = 1.0 - tight + f64::abs(input_sample_r) * tight;
            } else {
                offset = 1.0 + tight + (1.0 - f64::abs(input_sample_r)) * tight;
            }
            offset = offset.clamp(0.0, 1.0);
            self.iir_sample1_er = self.iir_sample1_er * (1.0 - offset * iir_amount)
                + input_sample_r * (offset * iir_amount);
            lows = self.iir_sample1_er;
            input_sample_r -= lows;
            temp = lows;
            if lows < 0.0 {
                lows = -f64::sin(-lows * 1.5707963267949);
            }
            if lows > 0.0 {
                lows = f64::sin(lows * 1.5707963267949);
            }
            lows -= temp;
            input_sample_r += lows;
            input_sample_r *= gaintrim;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(input_sample_l) * 1.57079633;
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            bridgerectifier =
                f64::abs(input_sample_l) * (1.0 - density) + bridgerectifier * density;
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (1.0 - density) + bridgerectifier * density;
            } else {
                input_sample_l = input_sample_l * (1.0 - density) - bridgerectifier * density;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            bridgerectifier = f64::abs(input_sample_r) * 1.57079633;
            bridgerectifier = f64::sin(bridgerectifier) * 1.57079633;
            bridgerectifier =
                f64::abs(input_sample_r) * (1.0 - density) + bridgerectifier * density;
            bridgerectifier = f64::sin(bridgerectifier);
            if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (1.0 - density) + bridgerectifier * density;
            } else {
                input_sample_r = input_sample_r * (1.0 - density) - bridgerectifier * density;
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
