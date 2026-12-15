//! Low- and high-pass banks, first-difference shaping and moving biquads.
use super::{Bandpass, Coefficients, Highpass, Lowpass, Notch, Response, Section, limits::Direct};

type Frame = [f64; 2];

#[derive(Debug)]
pub struct Tuning<const N: usize>([Coefficients; N]);
impl<const N: usize> Tuning<N> {
    pub fn new<R: Response>(frequency: f64, resonance: [f64; N]) -> Self {
        Self(resonance.map(|q| Coefficients::tune::<R>(frequency, q)))
    }
}

#[derive(Debug, Default)]
pub struct Cut([Section; 3]);
impl Cut {
    pub fn process(&mut self, mut input: Frame, tuning: &Tuning<3>, enabled: bool) -> Frame {
        if !enabled {
            // The bypass in BiquadHiLo clears only the first section.
            self.0[0] = Section::default();
            return input;
        }
        for (section, coefficients) in self.0.iter_mut().zip(tuning.0) {
            input = section.filter::<false>(input, coefficients);
        }
        input
    }
}

#[derive(Debug, Default)]
pub struct Slew {
    sections: [Direct; 4],
    previous: [Frame; 3],
}

impl Slew {
    pub fn process(&mut self, mut frame: Frame, tuning: &Tuning<4>, levels: [f64; 3]) -> Frame {
        for (i, level) in levels.into_iter().enumerate() {
            if level <= 0.0 {
                break;
            }
            let filtered = self.sections[i].filter::<false>(frame, tuning.0[i]);
            let slope = std::array::from_fn(|ch| {
                (filtered[ch] - self.previous[i][ch]) * std::f64::consts::LN_10
            });
            self.previous[i] = filtered;
            frame = crate::math::mix(frame, slope, level);
        }
        if levels[0] > 0.0 {
            let final_low = self.sections[3].filter::<false>(frame, tuning.0[3]);
            frame = crate::math::mix(frame, final_low, levels[0]);
        }
        frame.map(|x| x.clamp(-1.0, 1.0))
    }
}

#[derive(Debug, Default)]
pub struct MovingFilter(Direct);
impl MovingFilter {
    pub fn process(&mut self, input: Frame, mode: i32, k: f64, q: f64, norm: f64) -> Frame {
        let feedforward = match mode {
            1 => Lowpass::numerator(k, norm, q),
            2 => Highpass::numerator(k, norm, q),
            3 => Bandpass::numerator(k, norm, q),
            _ => Notch::numerator(k, norm, q),
        };
        let feedback = [2.0 * (k * k - 1.0) * norm, (1.0 - k / q + k * k) * norm];
        self.0.filter::<false>(
            input,
            Coefficients {
                feedforward,
                feedback,
            },
        )
    }
}
