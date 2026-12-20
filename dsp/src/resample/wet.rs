//! Driven filters whose feedback nonlinearity is calibrated per sample.
//! Retuning the poles alone does not give the same closed-loop gain.
use super::{Parallel, WetClock};
use crate::{Kernel, Precision};

/// Use only with a kernel that has independent sample updates and a
/// linear dry/wet control. Apply that control to the two aligned paths
/// so a bypassed signal never passes through the conversion filter.
#[derive(Debug, Default)]
pub struct Wet<T, const N: usize, const MIX: usize> {
    wet: T,
    converter: Parallel<[f32; N]>,
}

impl<T: Kernel<N>, const N: usize, const MIX: usize> Kernel<N> for Wet<T, N, MIX> {
    fn reset(&mut self) {
        self.wet.reset();
        self.converter = Parallel::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const {
            assert!(MIX < N);
        }
        self.converter.configure(rate);
        if rate == WetClock::BASE {
            self.wet.render(precision, rate, params, left, right);
            return;
        }
        let dry = 1.0 - f64::from(params[MIX]);
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            if let Some(([mut a, mut b], mut controls)) =
                self.converter.capture(raw, raw.map(|x| x * dry), *params)
            {
                let mix = f64::from(controls[MIX]);
                controls[MIX] = 1.;
                self.wet.render(
                    Precision::Double,
                    WetClock::BASE,
                    &controls,
                    std::slice::from_mut(&mut a),
                    std::slice::from_mut(&mut b),
                );
                self.converter.push([a * mix, b * mix]);
            }
            let (wet, direct) = self.converter.frame();
            *l = direct[0] + wet[0];
            *r = direct[1] + wet[1];
        }
    }
}
