//! Weave · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::console::purest::{Fader, sine_series, timing};

#[derive(Default)]
struct State {
    input: Fader,
    output: Fader,
    compensation: [airwindows_dsp::clip::TimedCompensation; 2],
    noise: noise::Stereo,
}

fn spiral(input: f64) -> f64 {
    if input == 0.0 {
        return input;
    }
    let sample = input.clamp(-1.0, 1.0) * 1.27;
    let weave = sample.abs().sqrt();
    sine_series(sample * weave) / weave
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[input, smooth, output] = params;
        let timing = timing(rate, smooth);
        for stage in &mut self.compensation {
            stage.prepare(rate, 44100.);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let drive = self.input.gain(&timing, f64::from(input) * 10.0) * 0.5;
            let gain = self.output.gain(&timing, f64::from(output)) * 0.5;
            let signal = self.noise.high_gain_input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let x = signal[i] * drive;
                self.compensation[i].apply(x, spiral(x)) * gain
            });
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
