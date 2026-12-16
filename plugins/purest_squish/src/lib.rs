//! PurestSquish · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::squish, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Channel {
    compressor: squish::Compressor,
    bass: [f64; 5],
}

impl Channel {
    fn gain(&mut self, input: f64, threshold: f64, cutoff: f64, scale: f64) -> f64 {
        self.compressor.process(scale, |bank| {
            // Both detectors hear the same input through independent highpasses.
            let low = &mut self.bass[bank];
            *low = *low * (1.0 - cutoff) + input * cutoff;
            let level = (input - *low).abs();
            let target = (level > threshold).then(|| (threshold / level).max(threshold));
            (level, target)
        })
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[amount, bass, output, wet] = params;
        let scale = math::scale(sample_rate);
        let threshold = squish::threshold(amount);
        let cutoff = f64::from(bass).powf(4.0) / scale;
        let (drive, makeup) = squish::makeup(threshold);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let sample = dry[i] * drive;
                let gain = self.channels[i].gain(sample, threshold, cutoff, scale);
                sample * gain * (makeup * 0.5) * f64::from(output)
            });
            [*l, *r] = self
                .noise
                .output(math::mix(dry, frame, f64::from(wet)), precision);
        }
    }
}
