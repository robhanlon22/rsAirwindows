//! SubTight · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass, math, noise,
    stages::{Depth, StereoSilence},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    depth: Depth<16>,
    silence: StereoSilence,
    sub: [[f64; 16]; 2],
    noise: noise::Stereo,
}

impl State {
    fn set_depth(&mut self, stages: usize, frames: usize) {
        let previous = self.depth.active_count();
        self.depth.advance(stages, frames, |i| {
            for channel in &mut self.sub {
                channel[i] = 0.;
            }
        });
        // At low levels each extra pole doubles the gain near DC.
        // Trim already compensates new input. Scale the history as well,
        // without boosting it when the slope gets shallower.
        if previous > 0 && stages > previous {
            let divisor = f64::from(1u32 << (stages - previous));
            for channel in &mut self.sub {
                for sample in &mut channel[..stages] {
                    *sample /= divisor;
                }
            }
        }
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [trim, steep] = params.map(f64::from);
        let slope = steep.powf(2.0);
        let stages = ((slope * 16.0) as usize).max(1);
        let trim = (trim * 0.3 + slope * 0.2).powf(stages as f64) / math::scale(rate);
        if left.is_empty() {
            return;
        }
        self.set_depth(stages, left.len());
        // Briefly engaging a pole restarts its bypass timer. A long
        // quiet stretch on that channel must still retire the old bass.
        let quiet = self.silence.count_block([left, right]);
        for (channel, frames) in self.sub.iter_mut().zip(quiet) {
            if frames > 0 {
                channel[stages..].fill(0.);
            }
        }
        let gain = if stages % 2 == 1 { -16. } else { 16. };
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let sub = bass::extract(input[i] * trim, &mut self.sub[i][..stages]);
                input[i] - sub * gain
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_bass_expires_only_on_the_quiet_channel() {
        let mut state = State::default();
        let mut bass_tone = std::array::from_fn::<_, 256, _>(|i| {
            0.125 * ((i + 1) as f64 * std::f64::consts::TAU * 80. / 44100.).sin()
        });
        let mut other = bass_tone;
        state.render(
            Precision::Double,
            44100.,
            &[1., 0.5],
            &mut bass_tone,
            &mut other,
        );
        let previous = state.sub[1][3];
        assert_ne!(previous, 0.);
        for gap in [1024, 1024, 1] {
            state.render(
                Precision::Double,
                44100.,
                &[1., 0.49],
                &mut vec![0.; gap],
                &mut vec![0.125; gap],
            );
            if gap == 1024 {
                assert_eq!(state.sub[0][3], previous);
            }
            assert_eq!(state.sub[1][3], previous);
        }
        assert_eq!(state.sub[0][3], 0.);
    }
}
