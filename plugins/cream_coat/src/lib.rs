//! CreamCoat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::reverb::{Clock, Resampler, four::Coat, render::Predelay};

#[derive(Default)]
struct State {
    tank: Coat,
    predelay: Predelay,
    sampler: Resampler,
    monitor: airwindows_dsp::resample::WetClock,
    mix: airwindows_dsp::ramp::Controls<2>,
    previous: [f64; 2],
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.predelay.reset();
        self.sampler = Resampler::default();
        self.monitor = Default::default();
        self.mix = Default::default();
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
        self.tank.regeneration(regen);
        let clock = Clock::fixed(resolution, rate);
        let length = Predelay::length(predelay, &clock);
        let balance = f64::from(mix) * 2.0;
        let dry_gain = (2.0 - balance).min(1.0);
        let wet_gain = balance.min(1.0) * balance.min(1.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (change, level) = self.tank.select(select, rate);
            if change {
                self.sampler = Default::default();
                self.monitor = Default::default();
                self.previous = [0.; 2];
            }
            // Unity regeneration would integrate the dry path's noise.
            let input = [*l, *r].map(noise::flush_tiny);
            if let Some(sample) = self.monitor.input(input, rate) {
                let at = self.predelay.begin_block(1);
                if let Some(input) = self.sampler.accumulate(sample, &clock) {
                    let delayed = self.predelay.process_at(input, length, at);
                    let source = std::array::from_fn(|i| delayed[i] + self.previous[i]);
                    self.previous = delayed;
                    self.sampler
                        .push(self.tank.process(source).map(|x| x / 32.0));
                }
                self.monitor.push(self.sampler.interpolate(&clock, 0.125));
            }
            let [wet_gain, dry_gain] = self.mix.follow([wet_gain, dry_gain], rate);
            let wet = self.monitor.smooth();
            let mixed = std::array::from_fn(|i| {
                wet[i].clamp(-1.0, 1.0) * level * wet_gain + dry[i] * dry_gain
            });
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
