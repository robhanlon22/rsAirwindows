//! DeRez2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Capture, Reducer, Settings},
    noise, resample,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    resample::Calibrated<State, 4, resample::Linear<3>, 44100, Capture<resample::Blend<3>>>,
    4,
    0b1000,
>;

#[derive(Debug, Default)]
struct State {
    reducer: Reducer,
    last_held: [f64; 2],
    hardness: airwindows_dsp::ramp::Control,
    noise: noise::Stereo,
}

// Hard crossfades between linear and μ-law quantization. Only the μ-law
// branch limits the input, so the linear branch can exceed full scale.
fn compress(sample: f64, hard: f64) -> f64 {
    let magnitude = sample.abs().min(1.0);
    let compressed = (1.0 + 255.0 * magnitude).ln() / 256.0_f64.ln();
    sample * hard + compressed.copysign(sample) * (1.0 - hard)
}

fn expand(sample: f64, hard: f64) -> f64 {
    let magnitude = sample.abs().min(1.0);
    let expanded = (256.0_f64.powf(magnitude) - 1.0) / 255.0;
    sample * hard + expanded.copysign(sample) * (1.0 - hard)
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [rate, resolution, hard, _] = *params;
        let settings = Settings::new(rate, resolution);
        let hard = f64::from(hard);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r];
            let previous = self.reducer.previous_input();
            let held = self.reducer.sample_and_hold(dry, &settings);
            let hard = self.hardness.at_rate(hard, sample_rate);
            // Soft inserts the previous dry sample whenever the held
            // waveform changes on that side, including the settling tick.
            let last = std::mem::replace(&mut self.last_held, held);
            let softened: [f64; 2] = std::array::from_fn(|ch| {
                if held[ch] == last[ch] {
                    held[ch]
                } else {
                    held[ch] * hard + previous[ch] * (1. - hard)
                }
            });
            let compressed = softened.map(|x| compress(x, hard));
            let quantized = self.reducer.quantize(compressed);
            let expanded = quantized.map(|x| expand(x, hard));
            [*l, *r] = self.noise.output(expanded, precision);
        }
    }
}

#[test]
fn soft_uses_the_previous_dry_sample_on_each_change_of_the_hold() {
    let mut state = State::default();
    let mut left = std::array::from_fn::<_, 132, _>(|i| (i + 1) as f64 / 256.);
    let mut right = [0.; 132];
    right[129] = 0.5;
    state.render(
        Precision::Double,
        44100.,
        &[0.5, 1., 0., 1.],
        &mut left,
        &mut right,
    );
    // The crossing and its settling tick both change the held signal.
    // Subsequent dry inputs, and changes on the other side, must not leak.
    assert!((left[128] - 0.5).abs() < 1e-14);
    assert!((left[129] - 129. / 256.).abs() < 1e-14);
    assert!((left[130] - 0.5038718399562582).abs() < 1e-14);
    assert_eq!(right, [0.; 132]);
}
