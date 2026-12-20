//! Fixed delay heads on the original side grid.
use airwindows_dsp::delay::{AudioGrid, AudioTap};

/// Width and Center can address eleven design ages plus the current
/// sample. Project those ages only when the session rate changes.
#[derive(Debug, Default)]
pub(super) struct TapGrid {
    rate: f64,
    heads: [AudioTap; 12],
}
impl TapGrid {
    pub(super) fn prepare(&mut self, rate: f64) {
        if self.rate != rate {
            self.rate = rate;
            let grid = AudioGrid::new(rate);
            self.heads = std::array::from_fn(|i| grid.tap(i));
        }
    }

    /// The original side delay blends two whole design taps.
    /// Keep that blend fixed as the distance between taps changes.
    pub(super) fn blend(&self, age: f64, at: impl Fn(usize) -> f64) -> f64 {
        let a = self.heads[age.floor() as usize].read(&at);
        if age.fract() == 0. {
            return a;
        }
        let b = self.heads[age.ceil() as usize].read(at);
        a * (1. - age.fract()) + b * age.fract()
    }
}

#[test]
fn the_tap_grid_preserves_both_quadratures_and_the_original_blend() {
    use std::f64::consts::PI;
    let mut grid = TapGrid::default();
    for rate in [44100., 44115., 48000., 88200., 96000., 192000.] {
        grid.prepare(rate);
        for n in 0..110 {
            let delay = f64::from(n) * 0.1;
            for hz in [0., 5120., 10240., 15360.] {
                for phase in [0., PI * 0.5] {
                    let f = |age: f64, clock: f64| (2. * PI * hz * age / clock + phase).cos();
                    let y = grid.blend(delay, |i| f(i as f64, rate));
                    let want = f(delay.floor(), 44100.) * (1. - delay.fract())
                        + f(delay.ceil(), 44100.) * delay.fract();
                    assert!(
                        (y - want).abs() < 3e-14,
                        "rate {rate} age {delay} Hz {hz}: {y} vs {want}"
                    );
                }
            }
        }
    }
}
