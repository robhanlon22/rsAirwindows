//! IronOxide5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, tape};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Effect,7,0b110>, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 7, State>;

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    oxide: tape::Oxide,
    controls: airwindows_dsp::ramp::Gains<4>,
    flutter: Flutter,
    previous: [f64; 2],
}

struct Flutter {
    history: [[f64; 2]; 31],
    cursor: usize,
    speed: f64,
    target: f64,
    phase: f64,
}

impl Default for Flutter {
    fn default() -> Self {
        Self {
            history: [[0.0; 2]; 31],
            cursor: 0,
            speed: 0.5,
            target: 0.5,
            phase: 0.0,
        }
    }
}

impl Flutter {
    fn read(&mut self, input: [f64; 2], depth: f64, scale: f64, seed: u32) -> [f64; 2] {
        self.history[self.cursor] = input;
        let offset = (1.0 + self.phase.sin()) * depth;
        let fraction = offset.fract();
        let first = (self.cursor + offset.floor() as usize) % 31;
        let second = (first + 1) % 31;
        self.cursor = (self.cursor + 30) % 31;
        let step = 0.006 / scale;
        self.speed = self.target * step + self.speed * (1.0 - step);
        self.phase += self.speed * (0.00581 / scale);
        self.phase += self.phase * (0.0005 * depth / scale / scale);
        if self.phase >= std::f64::consts::TAU {
            self.phase = 0.0;
            self.target = 0.02 + (f64::from(seed) / noise::UINT_MAX) * 0.98;
        }
        std::array::from_fn(|i| {
            self.history[first][i] * (1.0 - fraction) + self.history[second][i] * fraction
        })
    }
}

// At the midpoint the tape return vanishes. Below it the return
// reverses polarity and the original stays at unity gain.
impl airwindows_dsp::resample::Balance<7> for State {
    fn gains(p: &[f32; 7]) -> [f64; 2] {
        let wet = 2. * f64::from(p[6]) - 1.;
        [wet, 1. - wet.max(0.)]
    }
}

impl Kernel<7> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, high, low, depth, noise, trim, _] = params;
        let input_gain = 10_f64.powf((f64::from(drive) * 36.0 - 18.0) / 20.0);
        let output_gain = 10_f64.powf((f64::from(trim) * 36.0 - 18.0) / 20.0);
        let scale = math::scale(rate);
        let ips = tape::inches_per_second(high);
        let low = tape::inches_per_second(low);
        let depth = f64::from(depth).powf(2.0) * scale;
        let noise = f64::from(noise) * 0.5;
        let targets = [input_gain, output_gain, depth, noise];
        let response = tape::OxideResponse::new(low, ips, scale);
        let random = 0.04 + 0.11 / ips.sqrt();
        for (l, r) in left.iter_mut().zip(right) {
            let [input_gain, output_gain, depth, noise] = self.controls.follow(targets, rate);
            let input = self.noise.high_gain_input(*l, *r);
            let delayed = self.flutter.read(input, depth, scale, self.noise.left);
            let driven = self.oxide.process(delayed, input_gain, &response);
            let blur =
                (0.55 + random + f64::from(self.noise.right) / noise::UINT_MAX * random) * noise;
            let output = std::array::from_fn(|i| {
                let blurred = driven[i] * (1.0 - blur) + self.previous[i] * blur;
                blurred * output_gain
            });
            self.previous = input;
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
