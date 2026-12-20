//! SubTight · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass, math, noise, ramp,
    stages::{Depth, StereoSilence},
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::Calibrated<State,2,airwindows_dsp::resample::Unity,44100>, metadata::METADATA);

#[derive(Default)]
struct State {
    selection: ramp::Crossfade<f64>,
    paths: [Path; 2],
    silence: StereoSilence,
    noise: noise::Stereo,
}

// A fractional count changes the polarity and input trim of the whole
// detector. Keep the adjacent detector live only inside that narrow join.
#[derive(Clone, Default)]
struct Path {
    upper: Bass,
    lower: Option<Bass>,
}

impl Path {
    fn extract(
        &mut self,
        input: [f64; 2],
        order: f64,
        trim: Option<[f64; 2]>,
        quiet: [bool; 2],
        warp: f64,
    ) -> [f64; 2] {
        let stages = order.ceil() as usize;
        let previous = self.upper.depth.active_count();
        if stages > previous {
            self.lower = None;
        } else if stages < previous
            && let Some(lower) = self.lower.take()
        {
            self.upper = lower;
        }
        let weight = stages as f64 - order;
        if weight == 0. {
            self.lower = None;
            return self
                .upper
                .extract(input, stages, trim.map(|g| g[0]), quiet, warp);
        }
        let lower = self.lower.get_or_insert_with(|| self.upper.clone());
        math::mix(
            self.upper
                .extract(input, stages, trim.map(|g| g[0]), quiet, warp),
            lower.extract(input, stages - 1, trim.map(|g| g[1]), quiet, warp),
            weight,
        )
    }
}

#[derive(Clone, Default)]
struct Bass {
    depth: Depth<16>,
    sub: [[f64; 16]; 2],
    trim: f64,
}

impl Bass {
    fn extract(
        &mut self,
        input: [f64; 2],
        stages: usize,
        trim: Option<f64>,
        quiet: [bool; 2],
        warp: f64,
    ) -> [f64; 2] {
        if let Some(target) = trim {
            self.trim = target;
        }
        let previous = self.depth.active_count();
        self.depth.advance(stages, 1, |i| {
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
        let gain = if stages % 2 == 1 { -16. } else { 16. };
        std::array::from_fn(|ch| {
            if quiet[ch] {
                self.sub[ch][stages..].fill(0.);
            }
            gain * bass::extract_at(input[ch] * self.trim, &mut self.sub[ch][..stages], warp)
        })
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
        let stages = airwindows_dsp::stages::floor_depth((slope * 16.).max(1.));
        let level = trim * 0.3 + slope * 0.2;
        let trim = [
            level.powf(stages.ceil()),
            if stages.fract() == 0. {
                0.
            } else {
                level.powf(stages.floor())
            },
        ];
        let warp = bass::warp(math::scale(rate));
        self.silence.visit(left, right, |l, r, quiet| {
            let input = self.noise.high_gain_input(*l, *r);
            // Each path owns its trim, polarity and gain-adjusted history.
            // A reversal reuses both live filters without rescaling either.
            let (a, b, mix) = self.selection.prepare(stages, rate, &mut self.paths);
            let mut sub =
                self.paths[0].extract(input, a, (a == stages).then_some(trim), quiet, warp);
            if a != b {
                let other =
                    self.paths[1].extract(input, b, (b == stages).then_some(trim), quiet, warp);
                for i in 0..2 {
                    sub[i] += (other[i] - sub[i]) * mix;
                }
            }
            let frame = std::array::from_fn(|i| input[i] - sub[i]);
            [*l, *r] = self.noise.output(frame, precision);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversing_a_slope_pulse_restores_the_unscaled_path() {
        for rate in [44100., 48000., 96000., 192000.] {
            for n in 2..=16 {
                let edge = (n as f32 / 16.).sqrt();
                let lower = edge.next_down();
                let higher = edge.next_up().min(1.);
                for (start, other) in [(lower, higher), (higher, lower)] {
                    let probe = |edit| {
                        let mut state = State::default();
                        let mut left = std::array::from_fn::<_, 1024, _>(|i| {
                            0.2 * (std::f64::consts::TAU * 80. * i as f64 / rate).cos()
                        });
                        let mut right = left.map(|x| -x);
                        state.render(
                            Precision::Double,
                            rate,
                            &[0.8, start],
                            &mut left,
                            &mut right,
                        );
                        let mut out = [0.15; 2];
                        let mut r = [-0.15; 2];
                        for (i, slope) in [edit, start].into_iter().enumerate() {
                            state.render(
                                Precision::Double,
                                rate,
                                &[0.8, slope],
                                &mut out[i..=i],
                                &mut r[i..=i],
                            );
                        }
                        out
                    };
                    let held = probe(start);
                    let pulse = probe(other);
                    // Each extracted path is bounded at 4 after trim.
                    assert!((held[0] - pulse[0]).abs() <= 8. * 500. / rate + 1e-12);
                    assert_eq!(pulse[1], held[1]);
                }
            }
        }
    }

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
        let previous = state.paths[0].upper.sub[1][3];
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
                assert_eq!(state.paths[0].upper.sub[0][3], previous);
            }
            assert_eq!(state.paths[0].upper.sub[1][3], previous);
        }
        assert_eq!(state.paths[0].upper.sub[0][3], 0.);
    }
}
