//! Dubly2 · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, tape};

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
    encoders: [f64; 2],
    decoders: [f64; 2],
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
        let [enc_amount, enc_freq, drive, dec_amount, dec_freq, pad, wet] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let encode = enc_amount.powf(3.0) * 0.25;
        let decode = dec_amount.powf(3.0) * 0.25;
        let enc_freq = enc_freq / scale;
        let dec_freq = dec_freq / scale;
        let drive = drive * 2.0 + 1.0;
        let mut pad = pad * 2.0 + 1.0;
        if drive > 1.0 {
            pad += 0.005;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let processed = std::array::from_fn(|ch| {
                let mut x = dry[ch];
                x += tape::log_highs(x, &mut self.encoders[ch], enc_freq) * encode;
                if drive > 1.0 {
                    x *= drive;
                }
                x = x.clamp(-1.57079633, 1.57079633).sin();
                if pad > 1.0 {
                    x /= pad;
                }
                x - tape::log_highs(x, &mut self.decoders[ch], dec_freq) * decode
            });
            let mixed = math::mix(dry, processed, wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
