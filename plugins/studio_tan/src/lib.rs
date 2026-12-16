//! StudioTan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel,
    quantize::{self, Benford},
};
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

#[derive(Default)]
struct Channel {
    benford: Benford,
    previous: f64,
    older: f64,
}
#[derive(Default)]
struct State([Channel; 2]);
#[derive(Clone, Copy)]
enum Mode {
    Studio,
    Timbers,
    Benford,
}
impl Channel {
    fn quantize(&mut self, scaled: f64, mode: Mode) -> f64 {
        // All three modes share an error accumulator through automation changes.
        if matches!(mode, Mode::Benford) {
            return self.benford.quantize(scaled);
        }
        let error = &mut self.benford.shaping;
        let bright = matches!(mode, Mode::Studio);
        self.previous -= *error * if bright { 0.8 } else { 0.11 };
        let middle = self.previous + self.previous;
        let neighbors = scaled + self.older;
        let down = if bright {
            middle <= neighbors
        } else {
            middle >= neighbors
        };
        let output = if down {
            self.previous.floor()
        } else {
            (self.previous + 1.0).floor()
        };
        *error += output;
        *error -= self.previous;
        *error = error.clamp(-scaled.abs(), scaled.abs());
        self.older = self.previous;
        self.previous = scaled;
        output
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let index = MODES.index(params[0]);
        let scale = if index < 3 {
            quantize::HD
        } else {
            quantize::CD
        };
        let mode = match index % 3 {
            0 => Mode::Studio,
            1 => Mode::Timbers,
            _ => Mode::Benford,
        };
        for (l, r) in left.iter_mut().zip(right) {
            for (channel, sample) in self.0.iter_mut().zip([l, r]) {
                let output = channel.quantize(*sample * scale, mode) / scale;
                *sample = airwindows_dsp::clip::working_sample(output, precision).clamp(-1.0, 1.0);
            }
        }
    }
}
