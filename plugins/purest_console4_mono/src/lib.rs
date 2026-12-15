//! PurestConsole4Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, MonoKernel, Parameter, Precision};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "PurestConsole4Mono",
    "rspc4m",
    &[
        Parameter::new("Cha/Bus", 0.0).unit("mode"),
        Parameter::new("Smooth", 0.5),
        Parameter::new("Fader", 1.0),
    ],
);

use airwindows_dsp::{console::purest, noise};

#[derive(Default)]
struct State {
    strip: purest::Strip,
    noise: noise::Stereo,
}

impl MonoKernel<3> for State {
    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 3],
        samples: &mut [f64],
    ) {
        let &[mode, smooth, gain] = params;
        let timing = purest::timing(rate, smooth);
        let seed = &mut self.noise.left;
        for sample in samples {
            let input = noise::denormal(*sample, *seed);
            *sample = self
                .strip
                .process(input, f64::from(mode), &timing, f64::from(gain));
            // The mono AU dithers both host paths.
            noise::xorshift(seed);
            noise::dither(sample, *seed, 3.553e-44);
        }
    }
}
