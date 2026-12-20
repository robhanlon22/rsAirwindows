//! DeRez · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Capture, Reducer, Settings},
    noise, resample,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = resample::Calibrated<State, 2, (), 44100, Capture<()>>;

#[derive(Debug, Default)]
struct State {
    reducer: Reducer,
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
        let [rate, resolution] = *params;
        let settings = Settings::new(rate, resolution, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            // The smoothed step can still quantize after Rez returns to full.
            let input = [*l, *r];
            let held = self.reducer.sample_and_hold(input, &settings);
            [*l, *r] = self.noise.output(self.reducer.quantize(held), precision);
        }
    }
}
