//! Opt-in interpolation before the original continuous control curves.
//! Only a transition needs one-frame calls. Static presets keep the usual
//! block loop and have no startup transition or signal delay.
use super::Gains;
use crate::{Kernel, MonoKernel, Precision};
use std::ops::Range;

/// A set bit selects a normalized control in parameter order. Omit the
/// mask when every parameter is continuous. Leave setup controls, mode
/// selectors, delay addresses and internal ramps out of the selection.
#[derive(Debug, Default)]
pub struct Continuous<T, const N: usize, const MASK: u64 = { u64::MAX }, R = ()> {
    kernel: T,
    motion: Motion<N, R>,
}

#[derive(Debug, Default)]
struct Motion<const N: usize, R = ()> {
    rule: R,
    target: Option<[f32; N]>,
    gains: Gains<N>,
    moving: bool,
    tail: usize,
}

/// Optional state adjustment on a discrete edit. The ordinary ramp
/// uses the zero-sized default rule and never scans the audio.
pub(crate) trait Retarget<const N: usize>: Default + Send {
    /// Extra discrete controls that can change how state is transferred.
    /// These are observed at an edit but never interpolated.
    const WATCH: u64 = 0;

    const DURATION_SCALE: f64 = 1.;
    fn observe(&mut self, _left: &[f64], _right: &[f64]) {}
    fn retarget(&self, _gains: &mut Gains<N>, _old: &[f32; N], _new: &[f32; N]) {}
}
impl<const N: usize> Retarget<N> for () {}

impl<const N: usize, R: Retarget<N>> Motion<N, R> {
    #[inline]
    fn render<const MASK: u64>(
        &mut self,
        params: &[f32; N],
        rate: f64,
        len: usize,
        mut process: impl FnMut(&[f32; N], Range<usize>, usize),
    ) {
        const {
            assert!(
                N > 0
                    && N <= 64
                    && MASK != 0
                    && (MASK == u64::MAX || MASK.leading_zeros() as usize >= 64 - N)
            );
        }
        let rate = rate * R::DURATION_SCALE;
        let tail = std::mem::take(&mut self.tail);
        if let Some(old) = self.target {
            if (0..N).any(|i| (MASK | R::WATCH) & (1 << i) != 0 && params[i] != old[i]) {
                self.rule.retarget(&mut self.gains, &old, params);
                self.moving = true;
                self.target = Some(*params);
            }
        } else {
            self.gains.follow(params.map(f64::from), rate);
            self.target = Some(*params);
        }
        let mut i = 0;
        while self.moving && i < len {
            let values = self.gains.follow(params.map(f64::from), rate);
            let p = std::array::from_fn(|j| {
                if MASK & (1 << j) != 0 {
                    values[j] as f32
                } else {
                    params[j]
                }
            });
            process(&p, i..i + 1, tail.saturating_add(len - i - 1));
            i += 1;
            // Follow both stages through a live rate change or a reversal.
            self.moving = self.gains.moving(MASK);
        }
        if i < len {
            process(params, i..len, tail);
        }
    }
}

impl<T: Kernel<N>, const N: usize, const MASK: u64, R: Retarget<N>> Kernel<N>
    for Continuous<T, N, MASK, R>
{
    fn reset(&mut self) {
        self.motion = Motion::default();
        self.kernel.reset();
    }
    fn set_block_tail(&mut self, frames: usize) {
        self.motion.tail = frames;
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.motion.rule.observe(left, right);
        self.motion
            .render::<MASK>(params, rate, left.len(), |values, range, tail| {
                self.kernel.set_block_tail(tail);
                self.kernel.render(
                    precision,
                    rate,
                    values,
                    &mut left[range.clone()],
                    &mut right[range],
                );
            });
    }
}

impl<T: MonoKernel<N>, const N: usize, const MASK: u64> MonoKernel<N> for Continuous<T, N, MASK> {
    fn reset(&mut self) {
        self.motion = Motion::default();
        self.kernel.reset();
    }
    fn set_block_tail(&mut self, frames: usize) {
        self.motion.tail = frames;
    }
    fn render_mono(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; N],
        samples: &mut [f64],
    ) {
        self.motion
            .render::<MASK>(params, rate, samples.len(), |values, range, tail| {
                self.kernel.set_block_tail(tail);
                self.kernel
                    .render_mono(precision, rate, values, &mut samples[range]);
            });
    }
}

#[cfg(test)]
mod tests {
    use super::{Continuous, Motion};
    use crate::{MonoKernel, Precision};

    #[test]
    fn a_setting_loads_at_once_and_only_selected_controls_move() {
        let mut m = Motion::<3>::default();
        let first = [0.25, 1., 0.5];
        m.render::<5>(&first, 48000., 256, |p, r, tail| {
            assert_eq!(*p, first);
            assert_eq!((r, tail), (0..256, 0));
        });
        let mut previous = first;
        for i in 0..96 {
            let mode = (i % 2) as f32;
            m.render::<5>(&[1., mode, 0.], 48000., 1, |p, _, _| {
                assert_eq!(p[1], mode);
                assert!(p[0] >= previous[0] && p[2] <= previous[2]);
                if i == 0 {
                    assert!((p[0] - 0.25 - 0.75 / (48. * 48.)).abs() < 1e-7);
                }
                previous = *p;
            });
        }
        assert_eq!(previous, [1., 1., 0.]);
        assert!(!m.moving);
    }

    #[test]
    fn reversals_and_rate_changes_do_not_depend_on_buffer_splits() {
        let render = |stride: usize| {
            let mut m = Motion::<1>::default();
            let mut out = Vec::new();
            for (x, rate, len) in [(0., 44100., 1), (1., 44100., 32), (0., 192000., 512)] {
                for i in (0..len).step_by(stride) {
                    let n = stride.min(len - i);
                    m.tail = len - i - n;
                    m.render::<1>(&[x], rate, n, |p, r, tail| {
                        assert_eq!(tail, len - i - r.end);
                        out.extend(r.map(|_| p[0]));
                    });
                }
            }
            out
        };
        let samples = render(512);
        assert_eq!(samples, render(1));
        assert_eq!(samples, render(17));
        assert!(samples[32] > 0.1);
        assert!((samples[32] - samples[33]).abs() < 0.004);
        assert_eq!(samples[32 + 384], 0.);
    }

    #[derive(Default)]
    struct Readback;

    impl MonoKernel<1> for Readback {
        fn render_mono(&mut self, _: Precision, _: f64, p: &[f32; 1], samples: &mut [f64]) {
            samples.fill(f64::from(p[0]));
        }
    }

    #[test]
    fn reset_clears_an_in_flight_mono_edit() {
        let mut effect = Continuous::<Readback, 1>::default();
        let mut x = [0.; 8];
        for value in [1., 0.] {
            effect.render_mono(Precision::Double, 44100., &[value], &mut x);
        }
        assert!(x[0] > x[7] && x[7] > 0.);
        effect.reset();
        effect.render_mono(Precision::Double, 44100., &[0.25], &mut x);
        assert_eq!(x, [0.25; 8]);
    }
}
