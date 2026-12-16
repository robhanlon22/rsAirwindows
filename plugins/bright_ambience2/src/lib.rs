//! BrightAmbience2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math, noise,
    reverb::ambience::{Cluster, Delay},
};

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
struct State {
    delay: Delay<f32>,
    feedback: [f64; 2],
    noise: noise::Stereo,
}

struct Reflections {
    cluster: Cluster,
    normalizer: f64,
    return_scale: f64,
    amount: f64,
}

impl Reflections {
    fn new(start: f32, length: f32, feedback: f32) -> Self {
        let index = |x: f32| (f64::from(x).powf(2.0) * 480.0) as usize + 1;
        let cluster = Cluster::new(index(start), index(length));
        let count = cluster.count() as f64;
        Self {
            cluster,
            normalizer: count.sqrt(),
            return_scale: (count + 1.0).sqrt(),
            amount: 1.0 - (1.0 - f64::from(feedback)).powf(2.0),
        }
    }
}

impl State {
    fn reflect(&mut self, dry: [f64; 2], settings: &Reflections) -> [f64; 2] {
        let input = std::array::from_fn(|ch| {
            (dry[ch] + self.feedback[ch].sin() / settings.return_scale * settings.amount) as f32
        });
        let sum = settings.cluster.reflect(&mut self.delay, input);
        let echoes = sum.map(|x| x / settings.normalizer);
        // Each feedback smoother receives the opposite channel.
        self.feedback = std::array::from_fn(|ch| {
            self.feedback[ch] * (1.0 - settings.amount) + echoes[1 - ch] * settings.amount
        });
        echoes
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.feedback = [0.; 2];
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[start, length, feedback, mix] = params;
        let settings = Reflections::new(start, length, feedback);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let echoes = self.reflect(dry, &settings);
            [*l, *r] = self.noise.output(math::mix(dry, echoes, wet), precision);
        }
    }
}
