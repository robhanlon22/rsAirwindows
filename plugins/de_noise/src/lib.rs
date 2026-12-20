//! DeNoise · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, pear, ramp};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::RampedSplit<State,8>, metadata::METADATA);

struct Channel {
    poles: [[pear::Pole; 5]; 9],
    levels: [f64; 6],
}
impl Default for Channel {
    fn default() -> Self {
        Self {
            poles: Default::default(),
            levels: [1.0; 6],
        }
    }
}
struct Settings {
    thresholds: [f64; 6],
    frequencies: [pear::Tuning; 5],
    steps: [f64; 6],
}
impl Channel {
    fn reduce(&mut self, dry: f64, s: &Settings) -> f64 {
        let mut x = dry;
        // The nine crossover passes share six gain envelopes per channel.
        for poles in &mut self.poles {
            let mut low = x;
            let mut bands = [0.0; 6];
            for (i, (pole, freq)) in poles.iter_mut().zip(s.frequencies).enumerate() {
                let previous = low;
                low = freq.apply(pole, low);
                bands[i] = previous - low;
            }
            bands[5] = low;
            x = 0.0;
            for (i, sample) in bands.into_iter().enumerate() {
                let level = &mut self.levels[i];
                let step = s.steps[i];
                *level *= 1.0 - step;
                if sample.abs() >= s.thresholds[i] {
                    *level += 2.0 * step;
                }
                // Turning off a band must restore unity even at zero Speed.
                // Keep any excess charge for the next threshold change.
                *level = if s.thresholds[i] == 0.0 {
                    level.max(1.0)
                } else {
                    noise::flush_tiny(*level)
                };
                x += sample * level.min(1.0);
            }
        }
        x
    }
}
#[derive(Default)]
struct State {
    monitor: airwindows_dsp::ramp::Switch,
    mix: airwindows_dsp::ramp::Control,
    channels: [Channel; 2],
    noise: noise::Stereo,
}
impl airwindows_dsp::resample::Balance<8> for State {
    fn gains(p: &[f32; 8]) -> [f64; 2] {
        // At the monitor endpoint the direct path changes sign. The
        // highest band passes untouched when its threshold is zero.
        let mix = f64::from(p[7]);
        let send = ramp::engagement(mix);
        let monitor = 1. - send;
        let wet = send * mix + monitor;
        let dry = send * (1. - mix) - monitor;
        [if p[0] == 0. { wet } else { 0. }, dry]
    }
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequencies = pear::frequencies(sample_rate, [0.85, 1.9, 4.1, 6.2, 7.7]);
        let speed = f64::from(params[6]).powf(3.0) / math::scale(sample_rate);
        let settings = Settings {
            thresholds: std::array::from_fn(|i| (f64::from(params[i]) * 0.25).powf(4.0)),
            frequencies,
            steps: std::array::from_fn(|i| {
                if i == 0 {
                    speed
                } else {
                    speed * frequencies[i - 1].frequency
                }
            }),
        };
        let target = f64::from(params[7]);
        for (l, r) in left.iter_mut().zip(right) {
            let wet = self.mix.at_rate(target, sample_rate);
            let monitor = self
                .monitor
                .toward(1. - ramp::engagement(target), sample_rate);
            let dry = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let clean = self.channels[i].reduce(dry[i], &settings);
                let audio = clean * wet + dry[i] * (1. - wet);
                audio * (1. - monitor) + (clean - dry[i]) * monitor
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabling_bands_at_zero_speed_restores_only_their_gains() {
        let mut state = State::default();
        let mut left = [0.; 256];
        let mut right = [0.; 256];
        for _ in 0..32 {
            left.fill(0.);
            right.fill(0.);
            state.render(Precision::Double, 44_100., &[1.; 8], &mut left, &mut right);
        }
        let mut controls = [1.; 8];
        controls[6] = 0.;
        for band in 0..6 {
            controls[band] = 0.;
            left.fill(0.125);
            right.fill(-0.25);
            state.render(Precision::Double, 44_100., &controls, &mut left, &mut right);
            for channel in &state.channels {
                for (i, &gain) in channel.levels.iter().enumerate() {
                    assert_eq!(gain, if i <= band { 1. } else { 0. });
                }
            }
        }
        for (l, r) in left.into_iter().zip(right) {
            assert!((l - 0.125).abs() < 1e-12 && (r + 0.25).abs() < 1e-12);
        }
    }
}
