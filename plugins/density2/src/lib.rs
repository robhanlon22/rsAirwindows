//! Density2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, antialias, console, noise};

// The midpoint predictor, full-step highpass and residual taps form
// one two-phase correction. Keep untouched and linear gain at host rate.
impl airwindows_dsp::resample::Direct<4> for State {
    fn direct(input: [f64; 2], p: &[f32; 4]) -> [f64; 2] {
        let [_, _, trim, wet] = p.map(f64::from);
        input.map(|x| x * (1. - wet + trim * wet))
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 4>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked,4,0b1110>, metadata::METADATA);

#[derive(Default)]
struct State {
    drive: airwindows_dsp::ramp::Gains<1>,
    noise: noise::Stereo,
    channels: [Channel; 2],
}

#[derive(Default)]
struct Channel {
    residual: antialias::Residual,
    bass: [f64; 2],

    last: f64,
}

impl Channel {
    fn process(&mut self, x: f64, amount: f64, curve: &console::curve::Density) -> f64 {
        let midpoint = self.residual.midpoint(x);
        let half = self.correct(midpoint, 1, amount, curve);
        let full = self.correct(x, 0, amount, curve);
        let sample = x + (full + half + self.last) / 1.187;
        self.last = full / 2.0;
        sample
    }

    fn correct(
        &mut self,
        x: f64,
        bank: usize,
        amount: f64,
        curve: &console::curve::Density,
    ) -> f64 {
        let filtered = console::channel::highpass(x, &mut self.bass[bank], amount);
        let delta = curve.process(filtered) - x;
        self.residual.push(delta, bank)
    }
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
        let stages = console::curve::Density::stages(drive);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let [count] = self.drive.follow([stages], rate);
            let curve = console::curve::Density::from_stages(count);
            let processed: [f64; 2] =
                std::array::from_fn(|i| self.channels[i].process(input[i], amount, &curve) * trim);
            let output = std::array::from_fn(|i| input[i] * (1.0 - wet) + processed[i] * wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
