//! Hull · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, delay::History, noise};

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

type Frame = [f64; 2];

#[derive(Debug, Default)]
struct State {
    // The longest average includes the current frame and 2,000 older frames.
    input: History<Frame, 2048>,
    estimates: History<Frame, 64>,
    noise: noise::Stereo,
}

struct Windows {
    long: usize,
    short: usize,
    smoothing: usize,
}

impl Windows {
    fn new(frequency: f64, rate: f64) -> Self {
        let scale = ((1.0 / 96000.0) * rate).min(1.0);
        let depth = frequency.powf(3.0) * scale;
        Self {
            long: (depth * 2000.0 + 1.0) as usize,
            short: (depth * 1000.0 + 1.0) as usize,
            smoothing: ((depth * 2000.0).sqrt() + 1.0) as usize,
        }
    }
}

fn add(a: Frame, b: Frame) -> Frame {
    [a[0] + b[0], a[1] + b[1]]
}

impl State {
    fn low_pass(&mut self, input: Frame, windows: &Windows) -> Frame {
        self.input.push(input);
        let sum = |sum, offset| add(sum, self.input.at(offset));
        // Continue the long sum from the short one, preserving the
        // original newest-to-oldest addition order for both channels.
        let initial = (0..windows.short).fold([0.; 2], sum);
        let total = (windows.short..windows.long).fold(initial, sum);
        let recent = initial.map(|x| x * (1.0 / windows.short as f64));
        let estimate = std::array::from_fn(|ch| {
            recent[ch] + (recent[ch] - total[ch] * (1.0 / windows.long as f64))
        });
        self.estimates.push(estimate);
        let smooth = (0..windows.smoothing).fold([0.; 2], |sum, i| add(sum, self.estimates.at(i)));
        smooth.map(|x| x * (1.0 / windows.smoothing as f64))
    }
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.input.reset();
        self.estimates.reset();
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
        let windows = Windows::new(frequency, sample_rate);
        let wet = -(brightness * 2.0 - 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let low = self.low_pass(dry, &windows);
            let frame = std::array::from_fn(|ch| {
                if wet > 0.0 {
                    low[ch] * wet + dry[ch] * (1.0 - wet)
                } else {
                    (dry[ch] - low[ch]) * wet.abs() + dry[ch] * (1.0 + wet)
                }
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
