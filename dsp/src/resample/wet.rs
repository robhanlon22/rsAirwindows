//! Clock a nonlinear kernel on its design grid while keeping the
//! unmodified part of the input at full host bandwidth.
use super::{Parallel, WetClock};
use crate::{Kernel, Precision};

pub type Wet<T, const N: usize, const MIX: usize> = Calibrated<T, N, Linear<MIX>>;

/// The part of the output that can bypass both conversion filters.
/// A more complex mix can also include subtracted or mid/side audio.
pub trait Direct<const N: usize>: Default + Send {
    fn direct(input: [f64; 2], controls: &[f32; N]) -> [f64; 2];
}

#[derive(Debug, Default)]
pub struct Linear<const MIX: usize>;
impl<const N: usize, const MIX: usize> Direct<N> for Linear<MIX> {
    fn direct(input: [f64; 2], controls: &[f32; N]) -> [f64; 2] {
        const {
            assert!(MIX < N);
        }
        input.map(|v| v * (1. - f64::from(controls[MIX])))
    }
}

/// Only kernels with independent sample updates can use this path.
#[derive(Debug, Default)]
pub struct Calibrated<T, const N: usize, R = T> {
    wet: T,
    converter: Parallel<[f32; N]>,
    routing: std::marker::PhantomData<R>,
}

impl<T: Kernel<N>, const N: usize, R: Direct<N>> Kernel<N> for Calibrated<T, N, R> {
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
        self.converter.start_at_zero(rate);
        if rate == WetClock::BASE {
            self.wet.render(precision, rate, params, left, right);
            return;
        }
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            if let Some((frame, controls)) =
                self.converter.capture(raw, R::direct(raw, params), *params)
            {
                let [mut a, mut b] = frame;
                let direct = R::direct(frame, &controls);
                self.wet.render(
                    Precision::Double,
                    WetClock::BASE,
                    &controls,
                    std::slice::from_mut(&mut a),
                    std::slice::from_mut(&mut b),
                );
                self.converter.push([a - direct[0], b - direct[1]]);
            }
            let (wet, direct) = self.converter.frame();
            *l = direct[0] + wet[0];
            *r = direct[1] + wet[1];
        }
    }
}
