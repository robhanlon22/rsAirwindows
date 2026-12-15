//! Energy2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, resample};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Energy2",
    "rsenes",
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

type Frame = [f64; 2];

/// Hiss alternates between two accumulators. The second decay uses the
/// already decayed odd value, so the order matters even on the even phase.
#[derive(Debug, Default)]
struct Hiss {
    odd: Frame,
    even: Frame,
    use_even: bool,
}

impl Hiss {
    fn add(&mut self, previous: Frame, input: Frame, intensity: f64, correction: &mut Frame) {
        if intensity.abs() <= 0.0001 {
            return;
        }
        for ch in 0..2 {
            let delta = previous[ch] - input[ch];
            let (odd, even) = (&mut self.odd[ch], &mut self.even[ch]);
            if self.use_even {
                *even += delta;
                *odd -= delta;
                correction[ch] += *even * intensity;
            } else {
                *odd += delta;
                *even -= delta;
                correction[ch] += *odd * intensity;
            }
            *odd = (*odd - (*odd - *even) / 256.0) / 2.0;
            *even = (*even - (*even - *odd) / 256.0) / 2.0;
        }
        self.use_even = !self.use_even;
    }
}

/// Each active band transfers the difference from N-1 samples ago between
/// neighboring phases. Inactive bands freeze while input history advances.
#[derive(Debug)]
struct Band<const N: usize> {
    phases: [Frame; N],
    next: usize,
}

impl<const N: usize> Default for Band<N> {
    fn default() -> Self {
        Self {
            phases: [[0.0; 2]; N],
            next: 0,
        }
    }
}

impl<const N: usize> Band<N> {
    fn add(&mut self, history: &[Frame; 8], input: Frame, intensity: f64, correction: &mut Frame) {
        if intensity.abs() <= 0.0001 {
            return;
        }
        let previous = (self.next + N - 1) % N;
        for ch in 0..2 {
            let delta = history[N - 2][ch] - input[ch];
            self.phases[self.next][ch] += delta;
            self.phases[previous][ch] -= delta;
            correction[ch] += self.phases[self.next][ch] * intensity;
        }
        for [left, right] in &mut self.phases {
            *left /= 2.0;
            *right /= 2.0;
        }
        self.next = (self.next + 1) % N;
    }
}

#[derive(Debug, Default)]
struct Bands {
    history: [Frame; 8],
    hiss: Hiss,
    glitter: Band<3>,
    rat: Band<4>,
    fizz: Band<5>,
    scrape: Band<6>,
    chug: Band<7>,
    yowr: Band<8>,
    snarl: Band<9>,
}

impl Bands {
    fn correction(&mut self, input: Frame, levels: &[f64; 8]) -> Frame {
        let mut sum = [0.0; 2];
        let history = &self.history;
        self.hiss.add(history[0], input, levels[0], &mut sum);
        self.glitter.add(history, input, levels[1], &mut sum);
        self.rat.add(history, input, levels[2], &mut sum);
        self.fizz.add(history, input, levels[3], &mut sum);
        self.scrape.add(history, input, levels[4], &mut sum);
        self.chug.add(history, input, levels[5], &mut sum);
        self.yowr.add(history, input, levels[6], &mut sum);
        self.snarl.add(history, input, levels[7], &mut sum);
        self.history.copy_within(..7, 1);
        self.history[0] = input;
        sum
    }
}

#[derive(Debug, Default)]
struct State {
    bands: Bands,
    interpolation: resample::Interpolator,
    smooth: [[f64; 3]; 2],
    noise: noise::Stereo,
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.interpolation.configure(math::scale(rate));
        let [bands @ .., mix] = *params;
        let levels = bands.map(|x| -(f64::from(x) * 2.0 - 1.0).powf(3.0));
        let mix = f64::from(mix) * 2.0 - 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                let correction = self.bands.correction(dry, &levels);
                self.interpolation.push(correction.map(|x| x * mix));
            }
            let [a, b] = self.interpolation.frame();
            let output = [
                self.interpolation.smooth(a, &mut self.smooth[0]) + dry[0],
                self.interpolation.smooth(b, &mut self.smooth[1]) + dry[1],
            ];
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Bands;

    #[test]
    fn inactive_bands_freeze_but_history_continues() {
        let mut bands = Bands::default();
        let mut levels = [0.; 8];
        levels[1] = 1.;
        assert_eq!(bands.correction([1., -1.], &levels), [-1., 1.]);
        for _ in 0..9 {
            assert_eq!(bands.correction([0.25, 0.5], &[0.; 8]), [0., 0.]);
        }
        assert_eq!(bands.glitter.next, 1);
        assert_eq!(bands.correction([0., 0.], &levels), [0.25, 0.5]);
    }
}
