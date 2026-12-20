//! DrumSlam · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::channel::Bass,
    delay::{FractionalTap, Interval},
    distortion, math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3>, metadata::METADATA);

#[derive(Debug, Default)]
struct Crossover {
    bass: [Bass; 2],
    treble: [Bass; 2],
}

impl Crossover {
    fn lowpass(stages: &mut [Bass; 2], mut x: f64, amount: f64, lag: FractionalTap) -> f64 {
        for stage in stages {
            x = stage.lowpass_at(lag, x, amount);
        }
        x
    }

    fn split(&mut self, input: f64, lag: FractionalTap) -> [f64; 3] {
        let bass = Self::lowpass(&mut self.bass, input, 0.0819, lag);
        let body = Self::lowpass(&mut self.treble, input, 0.377933067, lag);
        [bass, body - bass, input - body]
    }
}

#[derive(Debug, Default)]
struct Channel {
    filters: Crossover,
    previous_mid: Interval,
}

impl Channel {
    fn process(&mut self, input: f64, [step, lag]: [FractionalTap; 2], drive: f64) -> f64 {
        let [low, mid, high] = self.filters.split(input * drive, lag);
        let low = distortion::cubic(low, 0.448) * drive;
        let high = distortion::cubic(high, 0.599) * drive;
        // The two crossovers alternate. The middle band's skew follows
        // consecutive samples, including those from the other bank.
        let mid = mid * drive;
        let skew = distortion::skew(&mut self.previous_mid, mid, distortion::SLEW_LIMIT, step);
        let mid = distortion::rectify(mid, skew, drive);
        (low + mid + high) / drive
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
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
        let [drive, output, wet] = params.map(f64::from);
        let drive = drive * 3.0 + 1.0;
        let scale = math::scale(rate);
        let taps = [
            FractionalTap::new(scale),
            FractionalTap::new(2. * scale - 1.),
        ];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed =
                std::array::from_fn(|ch| self.channels[ch].process(dry[ch], taps, drive) * output);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
