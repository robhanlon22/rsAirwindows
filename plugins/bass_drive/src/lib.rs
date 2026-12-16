//! BassDrive · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, noise};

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
struct State {
    noise: noise::Stereo,
    banks: [[Bands; 2]; 2],
    bank: usize,
}

#[derive(Default)]
struct Band {
    input: [f64; 7],
    output: [f64; 4],
}

impl Band {
    fn filter(&mut self, sample: f64, feedforward: [f64; 2], feedback: [f64; 4]) -> f64 {
        self.input.rotate_left(1);
        self.input[6] = sample;
        let [a, b, c, d, e, f, g] = self.input;
        let [x, y, z, w] = self.output;
        let [outer, center] = feedforward;
        let [p, q, r, s] = feedback;
        let out = a + g + outer * (b + f) - (c + e) + center * d + p * x + q * y + r * z + s * w;
        self.output = [y, z, w, out];
        out
    }
}

#[derive(Default)]
struct Bands {
    presence: Band,
    high: Band,
    mid: Band,
    low: Band,
}

impl Bands {
    fn sum(&mut self, x: f64, [presence, high, mid, low]: [f64; 4]) -> f64 {
        let drive = |amount: f64| clip::sine(x * amount) * amount;
        let presence = self.presence.filter(
            x * presence,
            [1.9152966321, -3.8305932641],
            [-0.2828214615, 0.2613069963, -0.8628193852, 0.5387164389],
        );
        let high = self.high.filter(
            drive(high),
            [-0.5141967433, 1.0283934866],
            [-0.2828214615, 1.0195930909, -1.9633013869, 2.1020162751],
        );
        let mid = self.mid.filter(
            drive(mid),
            [-1.179025779, 2.358051558],
            [-0.6292082828, 2.7785843605, -4.6638295236, 3.5142515802],
        );
        let low = self.low.filter(
            drive(low),
            [-1.9193504547, 3.8387009093],
            [-0.9195964462, 3.7538173833, -5.7487775603, 3.9145559258],
        );
        clip::sine(presence) + clip::sine(high) + mid + low
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [presence, high, mid, low, drive] = params.map(f64::from);
        let gains = [
            presence.powf(5.0) * 8.0,
            high.powf(3.0) * 4.0,
            mid.powf(2.0),
            low / 4.0,
        ];
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = &mut self.banks[self.bank];
            self.bank ^= 1;
            let output =
                std::array::from_fn(|i| clip::sine(bank[i].sum(input[i], gains) * (drive * 2.0)));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
