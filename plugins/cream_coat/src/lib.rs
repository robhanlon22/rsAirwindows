//! CreamCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 5, airwindows_dsp::reverb::Squared<4>>;

use airwindows_dsp::reverb::{Clock, Resampler, four::Coat, render::Predelay};

#[derive(Default)]
struct State {
    tank: Coat,
    predelay: Predelay,
    sampler: Resampler,
    previous: [f64; 2],
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.predelay.reset();
        self.sampler = Resampler::default();
        self.previous = [0.0; 2];
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [select, regen, resolution, predelay, _] = *params;
        self.tank.regeneration(regen);
        let clock = Clock::fixed(resolution);
        let length = Predelay::length(predelay, &clock);
        for (l, r) in left.iter_mut().zip(right) {
            let (change, level) = self.tank.select(select, rate);
            if change {
                self.sampler = Default::default();
                self.previous = [0.; 2];
            }
            // Unity regeneration would integrate the dry path's noise.
            let sample = [*l, *r].map(noise::flush_tiny);
            let at = self.predelay.begin_block(1);
            if let Some(input) = self.sampler.accumulate(sample, &clock) {
                let delayed = self.predelay.process_at(input, length, at);
                let source = std::array::from_fn(|i| delayed[i] + self.previous[i]);
                self.previous = delayed;
                self.sampler
                    .push(self.tank.process(source).map(|x| x / 32.0));
            }
            let mixed = self
                .sampler
                .interpolate(&clock, 0.125)
                .map(|x| x.clamp(-1., 1.) * level);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_noise_stays_out_of_the_predelay() {
        let mut state = State::default();
        let mut l = vec![0.; 8192];
        let mut r = vec![0.; 8192];
        state.render(
            Precision::Double,
            44_100.,
            &[0., 1., 1., 0.1, 1.],
            &mut l,
            &mut r,
        );
        assert!(l.into_iter().chain(r).all(|x| x == 0.));
    }
}
