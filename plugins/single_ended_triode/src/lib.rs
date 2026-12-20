//! SingleEndedTriode · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, noise, ramp};

airwindows_dsp::plugin!(stereo, ramp::Continuous<State, 4>, metadata::METADATA);

#[derive(Default)]
struct State(noise::Stereo);

fn triode(sample: f64, drive: f64, amount: f64) -> f64 {
    if drive == 0.0 {
        return sample;
    }
    let gain = drive + 0.001;
    // Undo the DC offset after applying the biased transfer curve.
    let shaped = (clip::sine(sample * gain - 0.5) + 0.5f64.sin()) / gain;
    // The biased sine has slope cos(0.5), even at vanishing drive.
    // Approach bypass before the crossover circuit.
    sample * (1. - amount) + shaped * amount
}

fn crossover(sample: f64, soft: f64, hard: f64) -> f64 {
    // Apply the two polarities separately. A soft crossing that lands
    // exactly on zero enters the negative branch of the hard stage.
    let signed = |sample: f64, magnitude: f64| {
        let level = magnitude.max(0.0);
        if sample > 0.0 { level } else { -level }
    };
    let mut x = sample;
    if soft > 0.0 {
        let magnitude = x.abs();
        x = signed(x, magnitude - soft * (magnitude + magnitude.sqrt()));
    }
    if hard > 0.0 {
        x = signed(x, x.abs() - hard);
    }
    x
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, ab, b, wet] = params.map(f64::from);
        let amount = ramp::engagement(drive);
        let drive = drive.powf(2.0) * 8.0;
        let soft = ab.powf(3.0) / 8.0;
        let hard = b.powf(7.0) / 8.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.0.input(*l, *r);
            let shaped = dry.map(|x| crossover(triode(x, drive, amount), soft, hard));
            [*l, *r] = self.0.output(math::mix(dry, shaped, wet), precision);
        }
    }
}
