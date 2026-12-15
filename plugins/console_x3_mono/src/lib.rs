//! ConsoleX3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::x3::Strip;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "ConsoleX3Mono",
    "rscx3m",
    &[
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5).unit("freq"),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
        Parameter::new("Thresh", 1.0).unit("comp"),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("Inv/Wet", 1.0),
        Parameter::new("Input", 0.5).unit("trim"),
        Parameter::new("Cha/Bus", 0.0).unit("mode"),
        Parameter::new("Smooth", 0.5),
        Parameter::new("More", 0.0).unit("tape"),
        Parameter::new("Lowpass", 1.0),
        Parameter::new("LowpasQ", 0.0),
        Parameter::new("Hipass", 0.0),
        Parameter::new("HipassQ", 0.0),
        Parameter::new("Fader", 1.0).unit("fader"),
    ],
);

struct State {
    strip: Strip<1>,
    seed: u32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            strip: Default::default(),
            seed: 123456789,
        }
    }
}
impl Kernel<21> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 21],
        left: &mut [f64],
        _right: &mut [f64],
    ) {
        let [controls @ .., fader] = *params;
        let mut settings = self
            .strip
            .settings(rate, &controls, [f64::from(fader).powf(2.0); 2]);
        for x in left {
            let input = noise::denormal(*x, self.seed);
            [*x] = self.strip.process([input], &mut settings);
            // The mono processor adds its tiny dither in both host formats.
            noise::xorshift(&mut self.seed);
            noise::dither(x, self.seed, 3.553e-44);
        }
    }
}
