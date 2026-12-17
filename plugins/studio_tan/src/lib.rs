//! StudioTan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
    quantize::{self, Benford},
    raw_quantizer::{Glitters, Rounding, Timbers},
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct Channel {
    benford: Benford,
    // Audio stays in sample units across word-length changes. Only the
    // quantization error is measured in steps of the selected quantizer.
    previous: Option<f64>,
    older: f64,
    error: f64,
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    selection: usize,
}

#[derive(Clone, Copy)]
enum Mode {
    Studio,
    Timbers,
    Benford,
}

impl Channel {
    fn quantize(&mut self, input: f64, scale: f64, mode: Mode) -> f64 {
        // NJAD needs no lookahead, but it must still advance the same
        // history and emit the preceding frame when the mode changes.
        let Some(pending) = self.previous.replace(input) else {
            return 0.0;
        };
        let dry = pending * scale;
        let feedback = match mode {
            Mode::Studio => 0.8,
            Mode::Timbers => 0.11,
            Mode::Benford => {
                self.older = pending;
                return self.benford.quantize(dry);
            }
        };
        let shaped = dry - self.error * feedback;
        let middle = shaped + shaped;
        let scaled = input * scale;
        let neighbors = scaled + self.older * scale;
        let down = if matches!(mode, Mode::Studio) {
            Glitters.round_down(middle, neighbors)
        } else {
            Timbers.round_down(middle, neighbors)
        };
        let output = if down {
            shaped.floor()
        } else {
            quantize::upper_step(shaped)
        };
        // Comparing with the shaped tap would feed the previous correction
        // back into the error and accumulate a bias even on a steady input.
        self.error = (self.error + (output - dry)).clamp(-scaled.abs(), scaled.abs());
        self.older = shaped / scale;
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
        if index != self.selection {
            for channel in &mut self.channels {
                channel.error = 0.0;
                channel.benford.shaping = 0.0;
            }
            self.selection = index;
        }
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
            for (channel, sample) in self.channels.iter_mut().zip([l, r]) {
                let output = channel.quantize(*sample, scale, mode) / scale;
                *sample = airwindows_dsp::clip::working_sample(output, precision).clamp(-1.0, 1.0);
            }
        }
    }
}
