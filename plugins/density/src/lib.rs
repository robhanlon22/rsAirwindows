//! Density · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, console, console::channel::Bass, delay::FractionalTap, math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,4,0b1110>, metadata::METADATA);

#[derive(Default)]
struct State {
    drive: airwindows_dsp::ramp::Gains<1>,
    noise: noise::Stereo,
    bass: [Bass; 2],
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, cutoff, trim, wet] = params.map(f64::from);
        let amount = cutoff.powf(3.0);
        let scale = math::scale(rate);
        let lag = FractionalTap::new(2. * scale - 1.);
        let stages = console::curve::Density::stages(drive);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let [count] = self.drive.follow([stages], rate);
            let curve = console::curve::Density::from_stages(count);
            let processed = std::array::from_fn(|i| {
                let x = input[i] - self.bass[i].lowpass_at(lag, input[i], amount);
                curve.process(x) * trim
            });
            let output = math::mix(input, processed, wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
