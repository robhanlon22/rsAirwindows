//! Hull · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Hull",
    "rshull",
    &[
        Parameter::new("Freq", 0.0),
        Parameter::new("Bright", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Debug)]
struct State {
    b_l: Box<[f64]>,
    b_r: Box<[f64]>,
    b_pointer: i32,
    c_l: [f64; 105],
    c_r: [f64; 105],
    c_pointer: i32,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            b_l: vec![0.0; 4005].into_boxed_slice(),
            b_r: vec![0.0; 4005].into_boxed_slice(),
            b_pointer: 1,
            c_l: [0.0; 105],
            c_r: [0.0; 105],
            c_pointer: 1,
            noise: noise::Stereo::default(),
        }
    }
}

fn moving_average(history: &mut [f64], position: usize, input: f64, window: usize) -> f64 {
    history[position] = input;
    history[position + 50] = input;
    let sum = history[position..position + window]
        .iter()
        .fold(0.0, |sum, x| sum + x);
    sum * (1.0 / window as f64)
}

fn extrapolate(line: &mut [f64], position: usize, input: f64, long: usize, short: usize) -> f64 {
    line[position] = input;
    line[position + 2000] = input;
    let history = &line[position..position + long];
    let initial = history[..short].iter().fold(0.0, |sum, x| sum + x);
    let total = history[short..].iter().fold(initial, |sum, x| sum + x);
    let recent = initial * (1.0 / short as f64);
    recent + (recent - total * (1.0 / long as f64))
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.b_l.fill(0.0);
        self.b_r.fill(0.0);
        self.b_pointer = 1;
        self.c_l = [0.0; 105];
        self.c_r = [0.0; 105];
        self.c_pointer = 1;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, brightness] = params.map(f64::from);
        let scale = ((1.0 / 96000.0) * sample_rate).min(1.0);
        let depth = frequency.powf(3.0) * scale;
        let long = (depth * 2000.0 + 1.0) as usize;
        let short = (depth * 1000.0 + 1.0) as usize;
        let smoothing = ((depth * 2000.0).sqrt() + 1.0) as usize;
        let wet = -(brightness * 2.0 - 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.b_pointer = (self.b_pointer - 1).rem_euclid(2000);
            self.c_pointer = (self.c_pointer - 1).rem_euclid(50);
            let mut history = [&mut self.b_l, &mut self.b_r];
            let mut smooth = [&mut self.c_l, &mut self.c_r];
            let frame = std::array::from_fn(|ch| {
                let signal =
                    extrapolate(history[ch], self.b_pointer as usize, dry[ch], long, short);
                let low = moving_average(smooth[ch], self.c_pointer as usize, signal, smoothing);
                if wet > 0.0 {
                    low * wet + dry[ch] * (1.0 - wet)
                } else {
                    (dry[ch] - low) * wet.abs() + dry[ch] * (1.0 + wet)
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
