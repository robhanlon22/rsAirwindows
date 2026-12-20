//! Reverb · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    reverb::modulated::{Cutoff, Settings, Tank},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 2, airwindows_dsp::reverb::SendGain<1>>;

#[derive(Default)]
struct State {
    tank: Tank,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.tank.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if left.is_empty() {
            return;
        }
        let [big, wet] = params.map(f64::from);
        let cutoff = Cutoff::Room((10000.0 - big * wet * 3000.0) / 44100.);
        let settings = Settings {
            cutoff,
            size: big.powf(2.0) * 75.0 + 25.0,
            damping: (1.0 - big) * 0.7,
            speed: 0.1,
            vibrato: 7.0,
            cross: 0.0,
            wet,
        };
        self.tank
            .render(precision, sample_rate, &settings, left, right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_changes_do_not_feed_the_input_guard_back_as_audio() {
        for precision in [Precision::Single, Precision::Double] {
            for big in [0., 0.5, 1.] {
                let mut state = State::default();
                for _ in 0..3072 {
                    for (rate, frames) in [(44_100., 1), (192_000., 3)] {
                        let mut l = [0.; 3];
                        let mut r = l;
                        // Empty callbacks must not consume the rate change.
                        state.render(precision, rate, &[big, 1.], &mut [], &mut []);
                        state.render(
                            precision,
                            rate,
                            &[big, 1.],
                            &mut l[..frames],
                            &mut r[..frames],
                        );
                        assert!(l.into_iter().chain(r).all(|x| x.abs() < 1e-6));
                    }
                }
            }
        }
    }
}
