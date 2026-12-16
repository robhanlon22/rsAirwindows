//! DrumSlam · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, distortion, math, noise};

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

#[derive(Debug, Default)]
struct Crossover {
    bass: [f64; 2],
    treble: [f64; 2],
}

impl Crossover {
    fn lowpass(stages: &mut [f64; 2], mut x: f64, amount: f64) -> f64 {
        for stage in stages {
            *stage = *stage * (1.0 - amount) + x * amount;
            x = *stage;
        }
        x
    }

    fn split(&mut self, input: f64, [low, high]: [f64; 2]) -> [f64; 3] {
        let bass = Self::lowpass(&mut self.bass, input, low);
        let body = Self::lowpass(&mut self.treble, input, high);
        [bass, body - bass, input - body]
    }
}

#[derive(Debug, Default)]
struct Channel {
    filters: [Crossover; 2],
    previous_mid: f64,
}

impl Channel {
    fn process(&mut self, input: f64, bank: usize, cutoffs: [f64; 2], drive: f64) -> f64 {
        let [low, mid, high] = self.filters[bank].split(input * drive, cutoffs);
        let low = distortion::cubic(low, 0.448) * drive;
        let high = distortion::cubic(high, 0.599) * drive;
        // The two crossovers alternate. The middle band's skew follows
        // consecutive samples, including those from the other bank.
        let mid = mid * drive;
        let skew = distortion::skew(&mut self.previous_mid, mid, distortion::SLEW_LIMIT);
        let mid = distortion::rectify(mid, skew, drive);
        (low + mid + high) / drive
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    bank: usize,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, output, wet] = params.map(f64::from);
        let drive = drive * 3.0 + 1.0;
        let scale = math::scale(rate);
        let cutoffs = [0.0819 / scale, 0.377933067 / scale];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| {
                self.channels[ch].process(dry[ch], self.bank, cutoffs, drive) * output
            });
            self.bank ^= 1;
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
