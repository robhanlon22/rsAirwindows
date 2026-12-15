//! Disintegrate · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Disintegrate",
    "rsdisi",
    &[
        Parameter::new("Top dB", 0.5).linear(60.0, 140.0),
        Parameter::new("BufSize", 0.5),
        Parameter::new("Layers", 0.2),
        Parameter::new("Filter", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

const DSC_BUF_MAX: i32 = 180;

// Record the gain with each delay tap. Rescale only the taps actually read,
// preserving the original bits when Top dB and sample rate stay constant.
#[derive(Debug, Clone, Copy)]
struct Tap {
    value: f64,
    scale: f64,
}

impl Tap {
    const EMPTY: Self = Self {
        value: 0.0,
        scale: 1.0,
    };

    fn read(self, scale: f64) -> f64 {
        if self.scale == scale {
            self.value
        } else {
            (self.value / self.scale) * scale
        }
    }
}

const LAYERS: usize = 20;
#[derive(Clone, Copy)]
struct Cursor {
    write: usize,
    position: f64,
    velocity: f64,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            write: 1,
            position: 0.0,
            velocity: 0.0,
        }
    }
}

struct Channel {
    history: Box<[[Tap; LAYERS]]>,
    cursors: [Cursor; LAYERS],
    output: f64,
    gain: f64,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            history: vec![[Tap::EMPTY; LAYERS]; DSC_BUF_MAX as usize].into_boxed_slice(),
            cursors: [Cursor::default(); LAYERS],
            output: 0.0,
            gain: 1.0,
        }
    }
}

struct Settings {
    gain: f64,
    length: usize,
    layers: usize,
    filter: f64,
    boost: f64,
}

impl Channel {
    fn process(&mut self, input: f64, settings: &Settings) -> f64 {
        let Settings {
            gain,
            length,
            layers,
            filter,
            boost,
        } = *settings;
        let mut sample = input * gain;
        for (index, cursor) in self.cursors[..layers].iter_mut().enumerate() {
            sample = (sample * boost).clamp(-0.222, 0.222);
            self.history[cursor.write][index] = Tap {
                value: sample,
                scale: gain,
            };
            cursor.position = cursor.position * (1.0 - filter) + cursor.velocity * filter;
            cursor.velocity =
                cursor.velocity * (1.0 - filter) + (sample * (sample * 0.25 - 0.5) * filter).abs();
            let offset = cursor.position * length as f64;
            let fraction = offset - offset.floor();
            // Only wrap negative offsets. A shorter automated length may
            // still read the previous ring for this sample.
            let read = |delay: usize| {
                let position = if delay > cursor.write {
                    cursor.write + length - delay
                } else {
                    cursor.write - delay
                };
                self.history[position][index].read(gain)
            };
            sample =
                read(offset as usize) * (1.0 - fraction) + read(offset as usize + 1) * fraction;
            cursor.write += 1;
            if cursor.write >= length {
                cursor.write = 0;
            }
        }
        self.output = self.output * filter + sample * (1.0 - filter);
        self.output / gain
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.history.fill([Tap::EMPTY; LAYERS]);
            channel.cursors.fill(Cursor::default());
            channel.output = 0.0;
            channel.gain = 1.0;
        }
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [top, size, layers, filter, wet] = params.map(f64::from);
        let gain = 6.4e-08 * 10.0f64.powf((60.0 + top * 80.0) / 20.0) * math::scale(sample_rate);
        let layers = (layers * LAYERS as f64) as usize;
        let filter = filter.powf(2.0);
        let settings = Settings {
            gain,
            length: (size * f64::from(DSC_BUF_MAX - 1) + 1.0) as usize,
            layers,
            boost: 1.0 + filter / (layers + 1) as f64,
            filter: if filter == 0.0 { 1e-06 } else { filter },
        };
        for ch in &mut self.channels {
            if ch.gain != gain {
                ch.output = (ch.output / ch.gain) * gain;
                ch.gain = gain;
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|ch| {
                self.channels[ch].process(dry[ch], &settings) * wet + dry[ch] * (1.0 - wet)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_db_step_preserves_filter_and_delay_levels() {
        for layers in [0.0, 0.05] {
            let mut state = State::default();
            let mut left = [1.0; 256];
            let mut right = [-1.0; 256];
            state.render(
                airwindows_dsp::Precision::Double,
                44100.0,
                &[1.0, 1.0, layers, 0.7, 1.0],
                &mut left,
                &mut right,
            );
            let previous = [left[255], right[255]];
            // With no layers, hold the output filter. With one layer, read
            // buffered audio almost directly while the delay time stays put.
            let filter = if layers == 0.0 { 1.0 } else { 0.0 };
            let mut l = [0.0];
            let mut r = [0.0];
            state.render(
                airwindows_dsp::Precision::Double,
                44100.0,
                &[0.0, 1.0, layers, filter, 1.0],
                &mut l,
                &mut r,
            );
            assert!(previous[0] > 0.3 && previous[1] < -0.3);
            assert!((l[0] - previous[0]).abs() < 1e-12);
            assert!((r[0] - previous[1]).abs() < 1e-12);
        }
    }
}
