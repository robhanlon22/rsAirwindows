//! PurestEcho · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PurestEcho",
    "rspech",
    &[
        Parameter::new("Time", 1.0),
        Parameter::new("Tap 1", 1.0),
        Parameter::new("Tap 2", 0.0),
        Parameter::new("Tap 3", 0.0),
        Parameter::new("Tap 4", 0.0),
    ],
);

const TOTALSAMPLES: i32 = 65535;
#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    gcount: i32,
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
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 65535),
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 65535),
            gcount: 0,
            noise: noise::Stereo::default(),
        }
    }
}

struct Tap {
    position: usize,
    level: f64,
    before: f64,
    after: f64,
}

impl Tap {
    fn new(offset: f64, level: f64) -> Self {
        let position = offset as usize;
        let fraction = offset - position as f64;
        Self {
            position,
            level,
            before: (1.0 - fraction) * level,
            after: fraction * level,
        }
    }
}

fn echoes(history: &[f64], taps: &[Tap; 4]) -> f64 {
    // Accumulate side samples first, then centers, from longest to shortest.
    let mut output = history[taps[0].position.saturating_sub(1)] * taps[0].before;
    output += history[taps[0].position + 1] * taps[0].after;
    for tap in &taps[1..] {
        output += history[tap.position.saturating_sub(1)] * tap.before;
        output += history[tap.position + 1] * tap.after;
    }
    for tap in taps {
        output += history[tap.position] * tap.level;
    }
    output
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [time, a, b, c, d] = params.map(f64::from);
        let limit = (f64::from(TOTALSAMPLES) * 0.499) as i32;
        let span = f64::from(limit) * (time.powf(2.0) * 0.999);
        let taps = [
            Tap::new(span, d),
            Tap::new(span * 0.75, c),
            Tap::new(span * 0.5, b),
            Tap::new(span * 0.25, a),
        ];
        let gain = 1.0 / (1.0 + a + b + c + d);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.gcount < 0 {
                self.gcount = limit;
            }
            let write = self.gcount as usize;
            let process = |line: &mut [f64], sample: f64| {
                line[write] = sample * (gain * 0.5);
                line[write + limit as usize] = line[write];
                sample * gain + echoes(&line[write..], &taps)
            };
            let frame = [
                process(&mut self.d_l, dry[0]),
                process(&mut self.d_r, dry[1]),
            ];
            self.gcount -= 1;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
