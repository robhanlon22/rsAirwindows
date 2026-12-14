//! Edge · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Edge",
    "rsedge",
    &[
        Parameter::new("Gain", 0.1),
        Parameter::new("Lowpass", 1.0),
        Parameter::new("Highpass", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    fix_a: crate::biquad::Stereo,
    fix_b: crate::biquad::Stereo,
    fix_c: crate::biquad::Stereo,
    fix_d: crate::biquad::Stereo,
    fix_e: crate::biquad::Stereo,
    fix_f: crate::biquad::Stereo,
    fix_g: crate::biquad::Stereo,
    iir_sample_l: f64,
    iir_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_gain, control_lowpass, control_highpass, control_output, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let in_trim = f64::from(control_gain) * 4.0 + 0.5;
        let mut cutoff = f64::from(control_lowpass) * 25000.0 / sample_rate;
        cutoff = cutoff.clamp(0.001, 0.49);
        let mut iir_amount = f64::powf(f64::from(control_highpass), 3.0) * 0.5;
        if iir_amount < 1e-08 {
            iir_amount = 1e-08;
        }
        iir_amount /= overallscale;
        let out_pad = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        if self.fix_a.freq != cutoff {
            for (stage, resonance) in [
                (&mut self.fix_a, 4.46570214),
                (&mut self.fix_b, 1.51387132),
                (&mut self.fix_c, 0.93979296),
                (&mut self.fix_d, 0.70710678),
                (&mut self.fix_e, 0.59051105),
                (&mut self.fix_f, 0.52972649),
                (&mut self.fix_g, 0.50316379),
            ] {
                stage.freq = cutoff;
                stage.reso = resonance;
                stage.retune_lowpass();
            }
            // Only the last section feeds the output directly. When its poles
            // approach DC or Nyquist, a mismatch between the old integrators
            // can ring for hundreds of samples, even if both are small.
            let stage = &mut self.fix_g;
            let headroom = 4.0 * (1.0 - stage.b1.abs() + stage.b2).sqrt();
            for (first, second) in [
                (&mut stage.s_l1, &mut stage.s_l2),
                (&mut stage.s_r1, &mut stage.s_r2),
            ] {
                let mismatch = (*first - stage.b1.signum() * *second).abs();
                if mismatch > headroom {
                    let gain = headroom / mismatch;
                    *first *= gain;
                    *second *= gain;
                }
            }
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l = crate::noise::denormal(input_sample_l, self.noise.left);
            input_sample_r = crate::noise::denormal(input_sample_r, self.noise.right);
            if f64::abs(self.iir_sample_l) < 1.18e-33 {
                self.iir_sample_l = 0.0;
            }
            self.iir_sample_l =
                self.iir_sample_l * (1.0 - iir_amount) + input_sample_l * iir_amount;
            input_sample_l -= self.iir_sample_l;
            if f64::abs(self.iir_sample_r) < 1.18e-33 {
                self.iir_sample_r = 0.0;
            }
            self.iir_sample_r =
                self.iir_sample_r * (1.0 - iir_amount) + input_sample_r * iir_amount;
            input_sample_r -= self.iir_sample_r;
            let mut out_sample: f64 = self.fix_a.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_a.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            out_sample = self.fix_b.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_b.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            out_sample = self.fix_c.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_c.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            out_sample = self.fix_d.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_d.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            out_sample = self.fix_e.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_e.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            out_sample = self.fix_f.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_f.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l *= in_trim;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r *= in_trim;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            out_sample = self.fix_g.left(input_sample_l);
            input_sample_l = out_sample;
            out_sample = self.fix_g.right(input_sample_r);
            input_sample_r = out_sample;
            input_sample_l = input_sample_l * wet * out_pad + dry_sample_l * (1.0 - wet);
            input_sample_r = input_sample_r * wet * out_pad + dry_sample_r * (1.0 - wet);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
