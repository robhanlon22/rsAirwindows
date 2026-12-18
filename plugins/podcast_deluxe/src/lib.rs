//! PodcastDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, linked::podcast, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const GOLDEN: f64 = 0.6180339887498949;

// The original output clipper never stores a new previous sample, so
// every overload folds directly to the fixed inner level.
fn fold_peak(x: f64) -> f64 {
    if x.abs() > 0.999 {
        0.56_f64.copysign(x)
    } else {
        x
    }
}

#[derive(Default)]
struct State {
    // At 192 kHz, the longest delay is 100 frames.
    history: History<[[f64; 2]; 5], 100>,
    compressors: [podcast::Stage; 5],
    noise: noise::Stereo,
}
impl Kernel<1> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.compressors = Default::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_boost] = params;
        let overallscale = math::scale(sample_rate);

        let compress = 1.0 + (f64::from(control_boost) * 0.8).powf(2.0);
        let speeds = podcast::speeds(128.0 / compress.powf(2.0) * overallscale);
        let delays = [23.0, 19.0, 17.0, 13.0, 11.0].map(|n| (n * overallscale) as usize);
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            let mut sends = [[0.; 2]; 5];
            for (i, stage) in self.compressors.iter_mut().enumerate() {
                let delayed = self.history.at(delays[i] - 1)[i];
                sends[i] = std::array::from_fn(|ch| frame[ch] - delayed[ch] * GOLDEN);
                let shifted = std::array::from_fn(|ch| sends[i][ch] * GOLDEN + delayed[ch]);
                frame = stage.process(shifted, speeds[i], compress);
            }
            self.history.push(sends);
            [*l, *r] = self
                .noise
                .output(frame.map(|x| fold_peak(x / compress)), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overload_releases_to_quiet_audio_without_latching_or_inverting() {
        let mut state = State::default();
        let mut left = vec![4096.0; 4096];
        let mut right = vec![-4096.0; 4096];
        state.render(Precision::Double, 44100.0, &[1.0; 1], &mut left, &mut right);
        left.fill(1e-8);
        right.fill(-1e-8);
        state.render(Precision::Double, 44100.0, &[1.0; 1], &mut left, &mut right);
        assert!(
            left[4095].abs() < 1e-5 && right[4095].abs() < 1e-5,
            "quiet tail still clipped at {}, {}",
            left[4095],
            right[4095]
        );
        left.fill(0.125);
        right.fill(-0.125);
        state.render(Precision::Double, 44100.0, &[1.0; 1], &mut left, &mut right);
        assert!(
            left[4095] > 0.0 && right[4095] < 0.0,
            "unexpected output {}, {}",
            left[4095],
            right[4095]
        );
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0.]);
}
