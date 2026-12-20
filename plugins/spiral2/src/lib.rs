//! Spiral2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, console::channel::Bass, console::curve, delay::FractionalTap, math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 5>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bass: [Bass; 2],
    previous: [airwindows_dsp::delay::Interval; 2],
}

fn presence_curve(sample: f64, previous: f64) -> f64 {
    let magnitude = previous.abs();
    (sample * magnitude).sin() / if magnitude == 0.0 { 1.0 } else { magnitude }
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
        let &[drive, cutoff, presence, trim, wet] = params;
        let gain = (f64::from(drive) * 2.0).powf(2.0);
        let amount = f64::from(cutoff).powf(3.0);
        let scale = math::scale(rate);
        let lag = FractionalTap::new(2. * scale - 1.);
        let presence = f64::from(presence);
        let prior = FractionalTap::new(scale);
        let trim = f64::from(trim);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let shaped = std::array::from_fn(|i| {
                let driven = input[i] * gain;
                let high = driven - self.bass[i].lowpass_at(lag, driven, amount);
                let previous = self.previous[i].delay(input[i], prior);
                let body = curve::spiral(high) * trim;
                if presence > 0.0 {
                    let bright = presence_curve(high, previous * gain) * trim;
                    body * (1.0 - presence) + bright * presence
                } else {
                    body
                }
            });
            let output = math::mix(input, shaped, f64::from(wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
