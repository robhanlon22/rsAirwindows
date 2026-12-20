//! Energy2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, noise, resample,
    stages::{DampedIdle, StereoSilence},
};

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
        if intensity == 0. {
            return;
        }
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

/// Each active band transfers the difference from N-1 samples ago between
/// neighboring phases. Short pauses retain the phase accumulators.
/// Input history always advances, even when all bands are bypassed.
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
        if intensity == 0. {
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
    idle: [DampedIdle; 8],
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
    fn prepare(&mut self, updates: resample::Updates, levels: &[f64; 8], quiet: [usize; 2]) {
        // Clear stale band samples without resetting the odd/even
        // selection or phase counters.
        let phases: [&mut [Frame]; 8] = [
            &mut self.hiss.phases,
            &mut self.glitter.phases,
            &mut self.rat.phases,
            &mut self.fizz.phases,
            &mut self.scrape.phases,
            &mut self.chug.phases,
            &mut self.yowr.phases,
            &mut self.snarl.phases,
        ];
        for ((idle, cells), &level) in self.idle.iter_mut().zip(phases).zip(levels) {
            idle.on_updates(updates, level != 0., quiet, |ch, gain| {
                for frame in cells.iter_mut() {
                    frame[ch] = noise::flush_tiny(frame[ch] * gain);
                }
            });
        }
    }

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
    silence: StereoSilence,
    bands: Bands,
    converter: resample::Parallel<([f64; 8], f64)>,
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
        self.converter.configure(rate);
        let [bands @ .., mix] = *params;
        let levels = bands.map(|x| {
            let amount = -(f64::from(x) * 2.0 - 1.0).powf(3.0);
            if amount.abs() <= 0.0001 { 0. } else { amount }
        });
        let mix = f64::from(mix) * 2.0 - 1.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some((raw, (gains, mix))) =
                self.converter
                    .capture([*l, *r].map(noise::flush_tiny), dry, (levels, mix))
            {
                self.bands.prepare(
                    resample::Updates::TICK,
                    &gains,
                    self.silence.count_frame(raw),
                );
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
