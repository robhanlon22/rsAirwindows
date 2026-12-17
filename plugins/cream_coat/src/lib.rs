//! CreamCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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
        let [select, regen, resolution, predelay, mix] = *params;
        self.tank.tune(select, regen);
        let desired = (f64::from(resolution) / math::scale(rate)).clamp(0.0005, 1.0);
        let clock = Clock::legacy(1.0 / (1.0 / desired).floor());
        let length = Predelay::length(predelay, &clock);
        let balance = f64::from(mix) * 2.0;
        let dry_gain = (2.0 - balance).min(1.0);
        let wet_gain = balance.min(1.0) * balance.min(1.0);
        let start = self.predelay.begin_block(left.len());
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
            let dry = self.noise.input(*l, *r);
            // Unity regeneration would integrate the dry path's noise.
            let input = [*l, *r].map(noise::flush_tiny);
            if let Some(input) = self.sampler.accumulate(input, &clock) {
                let delayed = self
                    .predelay
                    .process_at(input, length, start.wrapping_add(i));
                let source = std::array::from_fn(|i| delayed[i] + self.previous[i]);
                self.previous = delayed;
                self.sampler
                    .push(self.tank.process(source).map(|x| x / 32.0));
            }
            let wet = self.sampler.interpolate(&clock, 0.125);
            let mixed =
                std::array::from_fn(|i| wet[i].clamp(-1.0, 1.0) * wet_gain + dry[i] * dry_gain);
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
