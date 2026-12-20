//! DubCenter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::dub, noise};

type Clocked = airwindows_dsp::resample::Divided<State, 10, airwindows_dsp::resample::Linear<9>>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked, 10>, metadata::METADATA);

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
        let settings = dub::Settings::new(params, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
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
