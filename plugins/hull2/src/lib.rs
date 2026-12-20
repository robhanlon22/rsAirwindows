//! Hull2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,3>, metadata::METADATA);

use airwindows_dsp::delay::Hull;

#[derive(Debug, Default)]
struct State {
    hull: Hull,
    bass: [[f64; 3]; 2],
    noise: noise::Stereo,
}

fn bass_band(history: &mut [f64], mut input: f64, amount: f64) -> f64 {
    for stage in &mut history[..3] {
        *stage = *stage * (1.0 - amount) + input * amount;
        if stage.abs() < 1.18e-37 {
            *stage = 0.0;
        }
        input = *stage;
    }
    input
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, mid, bass] = params.map(|x| f64::from(x) * 2.0);
        let scale = math::scale(sample_rate);
        let taps = Hull::taps(scale);
        let amount = if scale == 1. {
            0.125
        } else {
            -((-0.125_f64).ln_1p() / scale).exp_m1()
        };
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let body = self.hull.process(dry, &taps);
            let frame = std::array::from_fn(|ch| {
                let body = body[ch];
                let low = bass_band(&mut self.bass[ch], body, amount);
                low * bass + (body - low) * mid + (dry[ch] - body) * treble
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
