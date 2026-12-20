//! Channel5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::channel, noise};
use metadata::MODES;

type Clocked = channel::Clocked<State, 3>;
airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<Clocked,3,0b110>,metadata::METADATA);

#[derive(Default, Clone)]
struct State {
    bank: usize,
    bass: [[f64; 2]; 2],
    previous: [f64; 2],
    error: [f64; 2],
}

impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = MODES;
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[desk, drive, output] = params;
        let trim = f64::from(output);
        let model = channel::Model::new(MODES.index(desk));
        let density = f64::from(drive).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r];
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                let dry = channel::highpass(input[i], bass, model.bass);
                // Unlike the other Channel variants there is no input
                // noise to stop the two bass filters decaying indefinitely.
                *bass = noise::flush_tiny(*bass);
                let driven = channel::rectifier(dry, density);
                let limited = channel::limit(driven, self.previous[i], model.slew);
                self.previous[i] = limited;
                let sample = limited * trim;
                if precision.is_single() && trim != 0.0 {
                    // Return the last rounding residual once. Summing
                    // uncorrected errors leaves a signal even at Output 0.
                    let corrected = sample + self.error[i];
                    self.error[i] = noise::flush_tiny(corrected - f64::from(corrected as f32));
                    corrected
                } else {
                    self.error[i] = 0.;
                    sample
                }
            });
            [*l, *r] = output;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_periodic_rounding_error_cannot_build_a_dc_offset() {
        let mut state = State::default();
        for _ in 0..64 {
            let mut l: [f64; 1024] = std::array::from_fn(|i| if i % 4 < 2 { 1. } else { -1. });
            let mut r = l.map(|x| -x);
            state.render(Precision::Single, 44_100., &[0., 0., 1.], &mut l, &mut r);
            assert!(
                state
                    .error
                    .iter()
                    .all(|x| x.abs() < f64::from(f32::EPSILON))
            );
        }
        let mut l = [0.; 16];
        let mut r = l;
        state.render(Precision::Single, 44_100., &[0., 0., 0.], &mut l, &mut r);
        assert_eq!((l, r), ([0.; 16], [0.; 16]));
        assert_eq!(state.error, [0.; 2]);
    }

    #[test]
    fn both_bass_banks_settle_after_an_impulse() {
        let mut state = State::default();
        state.render(
            Precision::Double,
            44_100.,
            &[0., 0., 1.],
            &mut [0.125; 2],
            &mut [-0.125; 2],
        );
        for _ in 0..300 {
            state.render(
                Precision::Double,
                44_100.,
                &[0., 0., 1.],
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
        }
        assert_eq!(state.bass, [[0.; 2]; 2]);
    }
}
