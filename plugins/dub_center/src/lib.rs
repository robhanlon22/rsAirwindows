//! DubCenter · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, linked::dub, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DubCenter",
    "rsdbct",
    &[
        Parameter::new("TGrind", 0.9),
        Parameter::new("Grd/Out", 0.5).linear(-1.0, 1.0),
        Parameter::new("XOver", 0.74),
        Parameter::new("BsDrive", 1.0),
        Parameter::new("BsVoice", 0.95),
        Parameter::new("BassOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("SbDrive", 0.2),
        Parameter::new("SbVoice", 0.2),
        Parameter::new("SubOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    crossover: dub::Crossover,
    center: dub::Bass,
    noise: noise::Stereo,
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let levels = [params[1], params[5], params[8]].map(|v| f64::from(v) * 2.0 - 1.0);
        let settings = dub::Settings::new(params, sample_rate, levels);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (high, low) = self.crossover.split(dry, &settings);
            let bass = self.center.process(
                (low[0] + low[1]) / 2.0,
                (dry[0] + dry[1]) * 5.0,
                self.noise.left,
                &settings,
            );
            let mixed = settings.mix(dry, high, [bass; 2]);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
