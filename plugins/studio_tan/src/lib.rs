//! StudioTan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
    quantize::{self, Benford},
    raw_quantizer::{Glitters, Neighborhood, Rounding, Spacing, Timbers},
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct Channel {
    benford: Benford,
    // Audio stays in sample units across word-length changes. Only the
    // quantization error is measured in steps of the selected quantizer.
    history: Neighborhood,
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
    fn quantize(&mut self, input: f64, scale: f64, mode: Mode, space: Spacing, weight: f64) -> f64 {
        // NJAD needs no lookahead, but it must still advance the same
        // history and emit the preceding frame when the mode changes.
        let [older, pending, next] = self.history.push(input, space);
        if !self.history.ready(space) {
            return 0.0;
        }
        let dry = pending * scale;
        let feedback = match mode {
            Mode::Studio => 0.8,
            Mode::Timbers => 0.11,
            Mode::Benford => {
                return self.benford.quantize(dry);
            }
        };
        let shaped = dry - self.error * feedback;
        let middle = shaped + shaped;
        let scaled = next * scale;
        let neighbors = scaled + older * scale;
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
        self.error = (self.error + weight * (output - dry)).clamp(-scaled.abs(), scaled.abs());
        self.history.shape(shaped / scale);
        output
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let index = MODES.index(params[0]);
        if index != self.selection {
            for channel in &mut self.channels {
                channel.error = 0.0;
                channel.benford.clear_error();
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
        for ch in &mut self.channels {
            ch.benford.prepare(rate);
        }
        let space = Spacing::new(rate);
        let feedback: f64 = if matches!(mode, Mode::Timbers) {
            0.11
        } else {
            0.8
        };
        let weight = if rate == 44100. {
            1.
        } else {
            (1. - (1. - feedback).powf(44100. / rate)) / feedback
        };
        for (l, r) in left.iter_mut().zip(right) {
            for (channel, sample) in self.channels.iter_mut().zip([l, r]) {
                let output = channel.quantize(*sample, scale, mode, space, weight) / scale;
                *sample = airwindows_dsp::clip::working_sample(output, precision).clamp(-1.0, 1.0);
            }
        }
    }
}
