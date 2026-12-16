//! BrightAmbience3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients},
    math, noise, resample,
    reverb::ambience::{Cluster, Delay},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BrightAmbience3",
    "rsbrad",
    &[
        Parameter::new("Start", 1.0),
        Parameter::new("Length", 0.0),
        Parameter::new("Feedback", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    delay: Delay<f64>,
    feedback: [f64; 2],
    filters: [TransposedState; 2],
    smoothing: [[f64; 3]; 2],
    interpolation: resample::Interpolator,
    noise: noise::Stereo,
}

struct Reflections {
    cluster: Cluster,
    normalizer: f64,
    amount: f64,
    tuning: Coefficients,
}

impl Reflections {
    fn new(start: f32, length: f32, feedback: f32, rate: f64) -> Self {
        // Only the Start multiplication rounds to Float32.
        let start = (start * 400.0) as usize + 88;
        let length = (f64::from(length).powf(2.0) * 487.0) as usize + 1;
        let cluster = Cluster::new(start, length);
        let count = cluster.count() as f64;
        let amount = f64::from(feedback) * 0.25;
        let resonance = (count * 0.037 * amount).powf(2.0) + 0.01;
        Self {
            cluster,
            amount,
            normalizer: count.cbrt(),
            tuning: Coefficients::tune::<Bandpass>(1000.0 / rate, resonance),
        }
    }
}

impl State {
    fn reflect(&mut self, dry: [f64; 2], settings: &Reflections) {
        let input = [dry[0] + self.feedback[1], dry[1] + self.feedback[0]];
        let sum = settings.cluster.reflect(&mut self.delay, input);
        let echoes = sum.map(|x| x / settings.normalizer);
        self.feedback = std::array::from_fn(|ch| {
            self.filters[ch].bandpass(echoes[ch], settings.tuning).sin() * settings.amount
        });
        self.interpolation.push(echoes);
    }

    fn smoothed_frame(&mut self) -> [f64; 2] {
        let frame = self.interpolation.frame();
        std::array::from_fn(|ch| {
            self.interpolation
                .smooth(frame[ch], &mut self.smoothing[ch])
        })
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.feedback = [0.; 2];
        self.filters = Default::default();
        self.smoothing = [[0.; 3]; 2];
        self.interpolation = resample::Interpolator::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[start, length, feedback, mix] = params;
        let settings = Reflections::new(start, length, feedback, sample_rate);
        self.interpolation.configure(math::scale(sample_rate));
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                self.reflect(dry, &settings);
            }
            let mixed = math::mix(dry, self.smoothed_frame(), wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
