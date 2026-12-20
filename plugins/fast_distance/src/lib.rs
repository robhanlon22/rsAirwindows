//! FastDistance · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    distance::{Depth, Distance},
    noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    distance: Distance,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let depth = Depth::new(params[0]);
        let amount = Distance::coefficient(44100., sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let output = self.distance.process(
                [*l, *r].map(noise::float_history_sample),
                &depth,
                amount,
                sample_rate,
            );
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}

#[test]
fn zero_distance_keeps_the_dry_signal_at_host_rate() {
    airwindows_validation::checks::assert_direct_path(&DESCRIPTOR);
}
