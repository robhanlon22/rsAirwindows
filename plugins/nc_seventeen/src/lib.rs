//! NCSeventeen · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, math, noise};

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

struct Band {
    decay: f64,
    feedback: f64,
    limit: f64,
    feed_limit: f64,
}
impl Band {
    fn distort(&self, x: f64, level: &mut f64) -> f64 {
        let harmonic = 2.0 * (x * x).clamp(-1.0, 1.0) * *level;
        if *level > 0.0 {
            *level -= self.decay;
        }
        if *level < 0.0 {
            *level += self.decay;
        }
        let magnitude = x.abs().min(clip::SINE_LIMIT).sin();
        let shaped = if x > 0.0 { magnitude } else { -magnitude };
        if x > shaped {
            *level += (x - shaped).clamp(-self.feed_limit, self.feed_limit) * self.feedback;
        }
        if x < -shaped {
            *level -= (x + shaped).clamp(-self.feed_limit, self.feed_limit) * self.feedback;
        }
        *level = level.clamp(-1.0, 1.0);
        shaped / (1.0 + (*level * self.limit).abs()) + harmonic
    }
}
#[derive(Default)]
struct Channel {
    low: [f64; 2],
    bass: f64,
    treble: f64,
    full: f64,
}
impl Channel {
    fn process(&mut self, x: f64, lane: usize, [bass, treble, full]: &[Band; 3]) -> f64 {
        let low = self.low[lane] * 0.9 + x * 0.1;
        self.low[lane] = low;
        let low_band = bass.distort(low, &mut self.bass);
        let high_band = treble.distort(x - low, &mut self.treble);
        full.distort(low_band + high_band, &mut self.full)
    }
}
#[derive(Default)]
struct State {
    channels: [Channel; 2],
    lane: usize,
    noise: noise::Stereo,
}
impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_louder, control_output] = params;

        let scale = math::scale(sample_rate);
        let bands = [
            Band {
                decay: 0.0002364 / scale,
                feedback: 0.000243 / scale,
                limit: 0.39,
                feed_limit: 0.972,
            },
            Band {
                decay: 0.0005484 / scale,
                feedback: 0.000407 / scale,
                limit: 0.6,
                feed_limit: 0.972,
            },
            Band {
                decay: 0.0004716 / scale,
                feedback: 0.000326 / scale,
                limit: 0.36,
                feed_limit: 0.975,
            },
        ];
        let gain = 10.0_f64.powf(f64::from(control_louder) * 24.0 / 20.0);
        let output = f64::from(control_output);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|i| {
                (self.channels[i].process(dry[i] * gain, self.lane, &bands) * output)
                    .clamp(-0.95, 0.95)
            });
            self.lane ^= 1;
            [*l, *r] = self.noise.output(processed, precision);
        }
    }
}
