//! Energy2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, ramp, resample};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Frame = [f64; 2];

/// Hiss alternates between two accumulators. The second decay uses the
/// already decayed odd value, so the order matters even on the even phase.
#[derive(Debug, Default)]
struct Hiss {
    phases: [Frame; 2],
    use_even: bool,
}

impl Hiss {
    fn add(&mut self, previous: Frame, input: Frame, intensity: f64, correction: &mut Frame) {
        let [odd, even] = &mut self.phases;
        for ch in 0..2 {
            let delta = previous[ch] - input[ch];
            let (odd, even) = (&mut odd[ch], &mut even[ch]);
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

/// Each band transfers the difference from N-1 samples ago between
/// neighboring phases. Even at zero gain the cells decay normally.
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
    gains: ramp::Levels<8>,
    mix: ramp::Level,
    bands: Bands,
    converter: resample::Parallel<([f64; 8], f64)>,
    noise: noise::Stereo,
}

impl Kernel<9> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            gains: Default::default(),
            mix: Default::default(),
            bands: Default::default(),
            converter: airwindows_dsp::resample::Parallel::prepared(c),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.gains = Default::default();
        self.mix = Default::default();
        self.bands = Default::default();
        self.converter.reset();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.converter.configure(rate);
        let [bands @ .., mix] = *params;
        let levels = bands.map(|x| {
            let amount = -(f64::from(x) * 2.0 - 1.0).powf(3.0);
            if amount.abs() <= 0.0001 { 0. } else { amount }
        });
        let balance = f64::from(mix) * 2.0 - 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let mix = self.mix.follow(balance, rate);
            let dry = self.noise.input(*l, *r);
            if let Some((raw, (gains, mix))) =
                self.converter
                    .capture([*l, *r].map(noise::flush_tiny), dry, (levels, mix))
            {
                let gains = self.gains.follow(gains, resample::WetClock::BASE);
                let input = self.noise.input(raw[0], raw[1]);
                let correction = self.bands.correction(input, &gains);
                self.converter.push(correction.map(|x| x * mix));
            }
            let (wet, dry) = self.converter.frame();
            let output = std::array::from_fn(|ch| wet[ch] + dry[ch]);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Bands;

    #[test]
    fn muted_bands_keep_up_with_the_live_input() {
        let mut bands = Bands::default();
        let mut held = Bands::default();
        let mut levels = [0.; 8];
        levels[1] = 1.;
        for i in 0..45 {
            let input = [0.125 * f64::from(i), -0.25];
            assert_eq!(bands.correction(input, &[0.; 8]), [0.; 2]);
            held.correction(input, &levels);
        }
        assert_eq!(
            bands.correction([0.; 2], &levels),
            held.correction([0.; 2], &levels)
        );
    }
}
