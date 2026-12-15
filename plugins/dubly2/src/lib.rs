//! Dubly2 · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Dubly2",
    "rsdblz",
    &[
        Parameter::new("EncAmnt", 0.5),
        Parameter::new("EncFreq", 0.5),
        Parameter::new("TapeDrv", 0.0),
        Parameter::new("DecAmnt", 0.5),
        Parameter::new("DecFreq", 0.5),
        Parameter::new("Out Pad", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_enc_l: f64,
    iir_dec_l: f64,
    iir_enc_r: f64,
    iir_dec_r: f64,
    noise: noise::Stereo,
}

impl Kernel<7> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_enc_amnt,
            control_enc_freq,
            control_tape_drv,
            control_dec_amnt,
            control_dec_freq,
            control_out_pad,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let dubly_amount = f64::powf(f64::from(control_enc_amnt), 3.0) * 0.25;
        let iir_enc_freq = f64::from(control_enc_freq) / overallscale;
        let tape_drv = f64::from(control_tape_drv) * 2.0 + 1.0;
        let outly_amount = f64::powf(f64::from(control_dec_amnt), 3.0) * 0.25;
        let iir_dec_freq = f64::from(control_dec_freq) / overallscale;
        let mut out_pad = f64::from(control_out_pad) * 2.0 + 1.0;
        if tape_drv > 1.0 {
            out_pad += 0.005;
        }
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            self.iir_enc_l = self.iir_enc_l * (1.0 - iir_enc_freq) + input_sample_l * iir_enc_freq;
            self.iir_enc_r = self.iir_enc_r * (1.0 - iir_enc_freq) + input_sample_r * iir_enc_freq;
            let mut doubly: f64 = input_sample_l - self.iir_enc_l;
            doubly = doubly.clamp(-1.0, 1.0);
            if doubly > 0.0 {
                doubly = f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            if doubly < 0.0 {
                doubly = -f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            input_sample_l += doubly * dubly_amount;
            doubly = input_sample_r - self.iir_enc_r;
            doubly = doubly.clamp(-1.0, 1.0);
            if doubly > 0.0 {
                doubly = f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            if doubly < 0.0 {
                doubly = -f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            input_sample_r += doubly * dubly_amount;
            if tape_drv > 1.0 {
                input_sample_l *= tape_drv;
                input_sample_r *= tape_drv;
            }
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            if out_pad > 1.0 {
                input_sample_l /= out_pad;
                input_sample_r /= out_pad;
            }
            self.iir_dec_l = self.iir_dec_l * (1.0 - iir_dec_freq) + input_sample_l * iir_dec_freq;
            self.iir_dec_r = self.iir_dec_r * (1.0 - iir_dec_freq) + input_sample_r * iir_dec_freq;
            doubly = input_sample_l - self.iir_dec_l;
            doubly = doubly.clamp(-1.0, 1.0);
            if doubly > 0.0 {
                doubly = f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            if doubly < 0.0 {
                doubly = -f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            input_sample_l -= doubly * outly_amount;
            doubly = input_sample_r - self.iir_dec_r;
            doubly = doubly.clamp(-1.0, 1.0);
            if doubly > 0.0 {
                doubly = f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            if doubly < 0.0 {
                doubly = -f64::ln(1.0 + 255.0 * f64::abs(doubly)) / 2.40823996531;
            }
            input_sample_r -= doubly * outly_amount;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
