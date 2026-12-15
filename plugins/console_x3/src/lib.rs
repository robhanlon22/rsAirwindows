//! ConsoleX3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::x3::Strip;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleX3",
    "rscx3a",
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
        Parameter::new("Pan", 0.5).unit("pan"),
        Parameter::new("Fader", 1.0).unit("fader"),
    ],
);

#[derive(Default)]
struct State {
    strip: Strip<2>,
    noise: noise::Stereo,
}
impl Kernel<22> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 22],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [controls @ .., pan, fader] = *params;
        let output = console::purest::pan(f64::from(fader).powf(2.0), pan);
        let mut settings = self.strip.settings(rate, &controls, output);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = self.strip.process(input, &mut settings);
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
