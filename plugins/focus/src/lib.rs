//! Focus · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    biquad::TransposedState,
    distortion::{MODES, Shaper},
    filters::{Bandpass, Coefficients},
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Focus",
    "rsfocs",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 12.0).unit("dB"),
        Parameter::new("Focus", 0.5),
        Parameter::new("Mode", 0.5).menu(MODES),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    band: [TransposedState; 2],
    noise: noise::Stereo,
}

struct Settings {
    boost: f64,
    output: f64,
    coefficients: Coefficients,
    shaper: Shaper,
}

impl Settings {
    fn process(&self, history: &mut TransposedState, dry: f64) -> f64 {
        let filtered = history.bandpass(dry.sin(), self.coefficients);
        let band = filtered.clamp(-1.0, 1.0).asin();
        let remainder = dry - band;
        self.shaper.apply(band * self.boost) * self.output + remainder
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[boost, focus, mode, output, wet] = params;
        let resonance = (f64::from(focus).powf(3.0) * 2.0).powf(2.0) + 0.0001;
        let settings = Settings {
            boost: 10.0_f64.powf(f64::from(boost) * 12.0 / 20.0),
            output: f64::from(output),
            coefficients: Coefficients::tune::<Bandpass>(3515.775 / rate, resonance),
            shaper: Shaper::new(mode, 1.6),
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let output = std::array::from_fn(|ch| settings.process(&mut self.band[ch], dry[ch]));
            [*l, *r] = self
                .noise
                .output(math::mix(dry, output, f64::from(wet)), precision);
        }
    }
}
