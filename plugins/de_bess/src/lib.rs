//! DeBess · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};
use metadata::MODES;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

struct Channel {
    input: [f64; 41],
    motion: [f64; 41],
    ratio: [f64; 2],
    low: [f64; 2],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            input: [0.0; 41],
            motion: [0.0; 41],
            ratio: [1.0; 2],
            low: [0.0; 2],
        }
    }
}
#[derive(Default)]
struct State {
    channels: [Channel; 2],
    lane: usize,
    noise: noise::Stereo,
}
struct Settings {
    sharpness: f64,
    intensity: f64,
    speed: f64,
    depth: f64,
    filter: f64,
}
impl Channel {
    fn sibilance(&mut self, x: f64, s: &Settings) -> f64 {
        let end = s.sharpness as usize;
        self.input.copy_within(1..end, 2);
        self.input[1] = x;
        let slope = |i: usize| self.input[i] - self.input[i + 1];
        self.motion[1] = slope(1) * (slope(1) / 1.3);
        for i in 2..end {
            self.motion[i] = slope(i) * (slope(i - 1) / 1.3);
        }
        let change =
            |i: usize| (self.motion[i] - self.motion[i + 1]).abs() * s.sharpness * s.sharpness;
        let mut sense = change(1);
        for i in (1..end).rev() {
            let factor = change(i);
            if factor < 1.0 {
                sense *= factor;
            }
        }
        (1.0 + s.intensity * s.intensity * sense).min(s.intensity)
    }
    fn reduce(&mut self, x: f64, lane: usize, s: &Settings) -> f64 {
        let sense = self.sibilance(x, s);
        let low = &mut self.low[lane];
        *low = *low * (1.0 - s.filter) + x * s.filter;
        let ratio = &mut self.ratio[lane];
        *ratio = (*ratio * (1.0 - s.speed) + sense * s.speed).min(s.depth);
        if *ratio > 1.0 {
            *low + (x - *low) / *ratio
        } else {
            x
        }
    }
}
impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_intense,
            control_sharp,
            control_depth,
            control_filter,
            control_sense,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let intensity = f64::powf(f64::from(control_intense), 5.0) * (8192.0 / overallscale);
        let mut sharpness = f64::from(control_sharp) * 40.0;
        if sharpness < 2.0 {
            sharpness = 2.0;
        }
        let speed: f64 = 0.1 / sharpness;
        let depth: f64 = 1.0 / (f64::from(control_depth) + 0.0001);
        let iir_amount = f64::from(control_filter);
        let monitoring = MODES.index(control_sense) == 1;

        let settings = Settings {
            sharpness,
            intensity,
            speed,
            depth,
            filter: iir_amount,
        };
        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            let a = self.channels[0].reduce(x, self.lane, &settings);
            let b = self.channels[1].reduce(y, self.lane, &settings);
            self.lane ^= 1;
            let frame = if monitoring { [*l - a, *r - b] } else { [a, b] };
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
