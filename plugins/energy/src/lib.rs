//! Energy · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Energy",
    "rsener",
    &[
        Parameter::new("Hiss", 0.5).linear(-1.0, 1.0),
        Parameter::new("Glitter", 0.5).linear(-1.0, 1.0),
        Parameter::new("Rat", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fizz", 0.5).linear(-1.0, 1.0),
        Parameter::new("Scrape", 0.5).linear(-1.0, 1.0),
        Parameter::new("Chug", 0.5).linear(-1.0, 1.0),
        Parameter::new("Yowr", 0.5).linear(-1.0, 1.0),
        Parameter::new("Snarl", 0.5).linear(-1.0, 1.0),
        Parameter::new("I/Dr/Wt", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    history: [f64; 8],
    bands: [Band; 8],
}

/// Hiss through Snarl compare the input with samples one through eight
/// frames back. The corresponding resonators have periods two through nine.
#[derive(Default)]
struct Band {
    cells: [f64; 9],
    phase: usize,
}

impl Band {
    fn respond(&mut self, period: usize, difference: f64, intensity: f64) -> f64 {
        let previous = if self.phase == 0 {
            period - 1
        } else {
            self.phase - 1
        };
        self.cells[self.phase] += difference;
        self.cells[previous] -= difference;
        let correction = self.cells[self.phase] * intensity;
        self.phase = (self.phase + 1) % period;
        if period == 2 {
            // The even cell sees the newly damped odd cell.
            let [odd, even, ..] = &mut self.cells;
            *odd = (*odd - (*odd - *even) / 256.0) / 2.0;
            *even = (*even - (*even - *odd) / 256.0) / 2.0;
        } else {
            for cell in &mut self.cells[..period] {
                *cell /= 2.0;
            }
        }
        correction
    }
}

impl Channel {
    fn correct(&mut self, input: f64, intensities: &[f64; 8], mix: f64) -> f64 {
        let mut correction = 0.0;
        for (delay, band) in self.bands.iter_mut().enumerate() {
            correction += band.respond(delay + 2, self.history[delay] - input, intensities[delay]);
        }
        self.history.rotate_right(1);
        self.history[0] = input;
        input + correction * mix
    }
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let bipolar = |p: f32| f64::from(p) * 2.0 - 1.0;
        let intensities = std::array::from_fn(|i| -bipolar(params[i]).powf(3.0));
        let mix = bipolar(params[8]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|ch| self.channels[ch].correct(input[ch], &intensities, mix));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
