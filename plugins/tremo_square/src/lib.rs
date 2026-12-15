//! TremoSquare · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TremoSquare",
    "rstrsq",
    &[Parameter::new("Freq", 0.5), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    osc: f64,
    polarity_l: bool,
    mute_l: bool,
    polarity_r: bool,
    mute_r: bool,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freq, control_dry_wet] = params;
        let overallscale = math::scale(sample_rate);
        let increment = f64::powf(f64::from(control_freq), 4.0) / (50.0 * overallscale);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            self.osc += increment;
            if self.osc > 1.0 {
                self.osc = 0.0;
            }
            if input_sample_l < 0.0 {
                if self.polarity_l {
                    self.mute_l = self.osc < 0.5;
                }
                self.polarity_l = false;
            } else {
                if !self.polarity_l {
                    self.mute_l = self.osc < 0.5;
                }
                self.polarity_l = true;
            }
            if input_sample_r < 0.0 {
                if self.polarity_r {
                    self.mute_r = self.osc < 0.5;
                }
                self.polarity_r = false;
            } else {
                if !self.polarity_r {
                    self.mute_r = self.osc < 0.5;
                }
                self.polarity_r = true;
            }
            if self.mute_l {
                input_sample_l = 0.0;
            }
            if self.mute_r {
                input_sample_r = 0.0;
            }
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
