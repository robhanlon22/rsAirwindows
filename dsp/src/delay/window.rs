//! Short FIRs whose window length changes during playback. Record the
//! entire input timeline even when few or none of the taps contribute.
use super::TapHistory;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

#[derive(Debug)]
pub struct Window<const N: usize> {
    history: TapHistory<N>,
    current: [f64; N],
    target: [f64; N],
    key: Option<[f64; 2]>,
    active: usize,
    length: usize,
    remaining: usize,
}

impl<const N: usize> Default for Window<N> {
    fn default() -> Self {
        Self {
            history: TapHistory::default(),
            current: [0.; N],
            target: [0.; N],
            key: None,
            active: 1,
            length: 0,
            remaining: 0,
        }
    }
}

impl<const N: usize> Window<N> {
    /// Coefficient zero is the direct path. Following coefficients
    /// are one design sample apart, independent of the host rate.
    pub fn tune(
        &mut self,
        rate: f64,
        key: [f64; 2],
        length: usize,
        mut coefficient: impl FnMut(usize) -> f64,
    ) {
        self.history.prepare(crate::math::scale(rate));
        if self.key == Some(key) {
            return;
        }
        let count = length.clamp(1, N);
        for (i, w) in self.target[..count].iter_mut().enumerate() {
            *w = coefficient(i);
        }
        self.target[count..].fill(0.);
        self.length = count;
        if self.key.replace(key).is_none() {
            self.current = self.target;
            self.active = count;
        } else {
            self.active = self.active.max(count);
            self.remaining = ((rate * 0.002) as usize).max(1);
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.remaining == 1 {
            self.current = self.target;
            self.active = self.length;
            self.remaining = 0;
        } else if self.remaining > 1 {
            let step = 1. / self.remaining as f64;
            for (v, &target) in self.current[..self.active].iter_mut().zip(&self.target) {
                *v += (target - *v) * step;
            }
            self.remaining -= 1;
        }
        self.history
            .filter(input, self.current[0], &self.current[1..self.active])
    }
}

impl Window<64> {
    /// ResEQ2 and the two ConsoleM strips differ only in their
    /// normalization of the sweep control.
    pub fn peak(&mut self, rate: f64, frequency: f64, amount: f64) {
        let length = (amount * 63. + 1.) as usize;
        self.tune(rate, [frequency, amount], length, |i| {
            if i == 0 {
                return (1.5 - amount).min(1.);
            }
            let phase = i as f64 * frequency;
            let wave = if phase < FRAC_PI_4 {
                (phase * 4.).sin()
            } else {
                phase.cos()
            };
            let window = ((length - i) as f64 / length as f64 * FRAC_PI_2).sin();
            wave * frequency * window * amount
        });
    }
}
