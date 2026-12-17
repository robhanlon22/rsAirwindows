//! Reverb · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    reverb::modulated::{Cutoff, Settings, Tank},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    tank: Tank,
    rate: f64,
}

impl Kernel<2> for State {
    fn reset(&mut self) {
        self.tank.reset();
        self.rate = 0.;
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
        let frequency = (10000.0 - big * wet * 3000.0) / sample_rate;
        // Big and Wet move the filters only between 7 and 10 kHz. A
        // change of host rate can move the poles by several octaves
        // in one frame. Transfer the ringing state on those jumps.
        let cutoff = if self.rate == sample_rate || self.rate == 0. {
            Cutoff::Room(frequency)
        } else {
            Cutoff::Swept(frequency)
        };
        self.rate = sample_rate;
        let settings = Settings {
            cutoff,
            size: big.powf(2.0) * 75.0 + 25.0,
            damping: (1.0 - big) * 0.7,
            speed: 0.1,
            vibrato: 7.0,
            cross: 0.0,
            wet,
        };
        self.tank.render(precision, &settings, left, right);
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
