//! Crossfade complete filter responses without sweeping intermediate menu entries.
use crate::{Kernel, Menu, Precision, math, ramp};

/// Use only with small, fixed-size kernels whose clone never allocates.
/// The selected setting must depend only on its menu bin.
pub trait Select: Clone {
    const MODES: Menu;
}

/// Fork the live filter at the start of a change and retain the winning
/// history when the two millisecond fade finishes or reverses. A third
/// setting waits until only one branch is audible again.
#[derive(Debug, Default)]
pub struct Crossfade<T, const SLOT: usize = 0> {
    states: [T; 2],
    fade: ramp::Crossfade<usize>,
    tail: usize,
}

impl<T, const SLOT: usize> Crossfade<T, SLOT> {
    /// Read state shared by both modes, e.g. a chased wet level.
    pub fn primary(&self) -> &T {
        &self.states[0]
    }
}

impl<T: Kernel<N> + Select, const N: usize, const SLOT: usize> Kernel<N> for Crossfade<T, SLOT> {
    fn set_block_tail(&mut self, frames: usize) {
        self.tail = frames;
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
            assert!(SLOT < N);
        }
        let tail = std::mem::take(&mut self.tail);
        let requested = T::MODES.index(params[SLOT]);
        for i in 0..left.len() {
            let (a, b, mix) = self.fade.prepare(requested, rate, &mut self.states);
            if a == b && a == requested {
                self.states[0].set_block_tail(tail);
                self.states[0].render(precision, rate, params, &mut left[i..], &mut right[i..]);
                break;
            }
            let mut run = |lane: usize, choice| {
                let mut p = *params;
                p[SLOT] = T::MODES.normalized(choice).unwrap_or_default() as f32;
                let (mut x, mut y) = ([left[i]], [right[i]]);
                self.states[lane].set_block_tail(tail.saturating_add(left.len() - i - 1));
                self.states[lane].render(precision, rate, &p, &mut x, &mut y);
                [x[0], y[0]]
            };
            let first = run(0, a);
            [left[i], right[i]] = if a == b {
                first
            } else {
                math::mix(first, run(1, b), mix)
            };
        }
    }
}

/// Match the bandwidth split to the audible responses on both clocks.
/// A high-pass, for example, includes native bandwidth while a low-pass
/// removes it. Switching that term in a single frame can undo the fade.
pub type Split<T, const N: usize, Law = T> =
    crate::resample::Calibrated<Crossfade<T>, N, Law, 44100, Through<T>>;

#[derive(Debug, Default)]
pub struct Through<T> {
    paths: [ramp::Crossfade<usize>; 2],
    source: std::marker::PhantomData<T>,
}

impl<T: Select + Send + Default, const N: usize> crate::resample::Routing<N> for Through<T> {
    fn direct<R: crate::resample::Direct<N>>(
        &mut self,
        input: [f64; 2],
        p: &[f32; N],
        rate: f64,
        design: bool,
    ) -> [f64; 2] {
        let request = T::MODES.index(p[0]);
        self.paths[usize::from(design)].render(request, rate, |choice| {
            if choice == request {
                R::direct(input, p)
            } else {
                let mut selected = *p;
                selected[0] = T::MODES.normalized(choice).unwrap_or_default() as f32;
                R::direct(input, &selected)
            }
        })
    }
}
