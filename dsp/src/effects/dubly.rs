//! Dubly · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dubly",
    "rsdbly",
    &[Parameter::new("Dubly", 0.5), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    noise: crate::noise::Stereo,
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
        let &[control_dubly, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let dubly_amount = f64::powf(f64::from(control_dubly), 3.0) * 0.16;
        let outly_amount = f64::powf(f64::from(control_dubly), 3.0) * 0.160618;
        let gain: f64 = outly_amount + 1.0;
        let iir_amount: f64 = 0.4275 / overallscale;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - iir_amount) + input_sample_l * iir_amount;
            let mut doubly: f64 = input_sample_l - self.iir_sample_al;
            doubly = doubly.clamp(-1.0, 1.0);
            if doubly > 0.0 {
                doubly = f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            if doubly < 0.0 {
                doubly = -f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            input_sample_l += doubly * dubly_amount;
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - iir_amount) + input_sample_r * iir_amount;
            doubly = input_sample_r - self.iir_sample_ar;
            doubly = doubly.clamp(-1.0, 1.0);
            if doubly > 0.0 {
                doubly = f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            if doubly < 0.0 {
                doubly = -f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            input_sample_r += doubly * dubly_amount;
            input_sample_l *= gain;
            input_sample_l = f64::sin(input_sample_l);
            input_sample_l /= gain;
            input_sample_r *= gain;
            input_sample_r = f64::sin(input_sample_r);
            input_sample_r /= gain;
            self.iir_sample_bl =
                self.iir_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
            doubly = input_sample_l - self.iir_sample_bl;
            doubly = doubly.clamp(-1.0, 1.0);
            if doubly > 0.0 {
                doubly = f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            if doubly < 0.0 {
                doubly = -f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            input_sample_l -= doubly * outly_amount;
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
            doubly = input_sample_r - self.iir_sample_br;
            doubly = doubly.clamp(-1.0, 1.0);
            if doubly > 0.0 {
                doubly = f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            if doubly < 0.0 {
                doubly = -f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            input_sample_r -= doubly * outly_amount;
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
