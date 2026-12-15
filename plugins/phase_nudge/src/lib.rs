//! PhaseNudge · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PhaseNudge",
    "rspsng",
    &[
        Parameter::new("Phase Nudge", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    one: i32,
    maxdelay: i32,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 1503),
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 1503),
            one: 1,
            maxdelay: 9001,
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn retune(&mut self, target: i32) {
        if f64::abs(f64::from(self.maxdelay - target)) > 1500.0 {
            self.maxdelay = target;
        }
        if self.maxdelay < target {
            self.maxdelay += 1;
            self.d_l[self.maxdelay as usize] =
                (self.d_l[0] + self.d_l[(self.maxdelay - 1) as usize]) / 2.0;
            self.d_r[self.maxdelay as usize] =
                (self.d_r[0] + self.d_r[(self.maxdelay - 1) as usize]) / 2.0;
        }
        if self.maxdelay > target {
            self.maxdelay -= 1;
            self.d_l[self.maxdelay as usize] =
                (self.d_l[0] + self.d_l[self.maxdelay as usize]) / 2.0;
            self.d_r[self.maxdelay as usize] =
                (self.d_r[0] + self.d_r[self.maxdelay as usize]) / 2.0;
        }
    }

    fn allpass(&mut self, input: [f64; 2]) -> [f64; 2] {
        const GAIN: f64 = 0.6180339887498949;
        let write = self.one as usize;
        self.one -= 1;
        if self.one < 0 || self.one > self.maxdelay {
            self.one = self.maxdelay;
        }
        let read = self.one as usize;
        let process = |line: &mut [f64], sample: f64| {
            let send = sample - line[read] * GAIN;
            line[write] = send;
            send * GAIN + line[read]
        };
        [
            process(&mut self.d_l, input[0]),
            process(&mut self.d_r, input[1]),
        ]
    }
}

fn drive(input: f64) -> f64 {
    let sample = input / 4.0;
    let shaped = sample.abs().sin();
    if sample > 0.0 { shaped } else { -shaped }
}

fn restore(sample: f64) -> f64 {
    let correction = 1.0 - sample.abs().cos();
    let output = if sample > 0.0 {
        sample - correction
    } else {
        sample + correction
    };
    output * 4.0
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [phase, wet] = params.map(f64::from);
        let target = (phase.powf(3.0) * 1501.0) as i32;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            self.retune(target);
            let output = self.allpass(dry.map(drive)).map(restore);
            let frame = if wet < 1.0 {
                std::array::from_fn(|ch| dry[ch] * (1.0 - wet) + output[ch] * wet)
            } else {
                output
            };
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
