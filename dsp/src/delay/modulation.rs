//! Delay taps, pre-emphasis and sweep phases for chorus and pitch modulation.
use super::History;
use std::f64::consts::TAU;

/// Advance a forward sweep at less than one turn per tick.
#[inline]
pub fn advance_phase(phase: &mut f64, speed: f64) {
    *phase += speed;
    if *phase > TAU {
        *phase -= TAU;
    }
}

/// Double-precision delay for ADT and Vibrato. Both read the same
/// curved tap. ADT applies voice levels and Vibrato halves the result.
#[derive(Default, Debug)]
pub struct ModulatedDelay<const SPAN: usize>(History<[f64; 2], SPAN>);

impl<const SPAN: usize> ModulatedDelay<SPAN> {
    pub fn reset(&mut self) {
        self.0.reset();
    }
    pub fn record(&mut self, input: [f64; 2]) {
        self.0.push(input);
    }
    pub fn tap(&self, delay: f64) -> [f64; 2] {
        std::array::from_fn(|ch| curved_tap(delay, |index| self.0.at(index)[ch]))
    }
}

/// Three adjacent samples with the original curvature correction.
#[inline]
pub(crate) fn curved_tap(delay: f64, sample: impl Fn(usize) -> f64) -> f64 {
    let start = delay.floor() as usize;
    let fraction = delay - delay.floor();
    let [a, b, c] = [start, start + 1, start + 2].map(sample);
    a * (1.0 - fraction) + b + c * fraction - (a - b - (b - c)) / 50.0
}

#[derive(Default, Debug)]
struct Air {
    previous: f64,
    odd: f64,
    even: f64,
}

impl Air {
    fn correction(&mut self, input: f64, even: bool) -> f64 {
        let change = self.previous - input;
        let correction = if even {
            self.even += change;
            self.odd -= change;
            self.even
        } else {
            self.odd += change;
            self.even -= change;
            self.odd
        };
        self.odd = (self.odd - (self.odd - self.even) / 256.0) / 1.0001;
        self.even = (self.even - (self.even - self.odd) / 256.0) / 1.0001;
        self.previous = input;
        correction
    }
}

/// The odd and even accumulators alternate once per stereo frame.
#[derive(Debug, Default)]
pub struct Emphasis {
    channels: [Air; 2],
    even: bool,
}

impl Emphasis {
    pub fn process(&mut self, dry: [f64; 2]) -> [f64; 2] {
        self.apply(dry, 1.0)
    }

    fn apply(&mut self, dry: [f64; 2], brightness: f64) -> [f64; 2] {
        let even = self.even;
        self.even = !even;
        std::array::from_fn(|ch| dry[ch] + self.channels[ch].correction(dry[ch], even) * brightness)
    }

    // These three chorus effects start one tick ahead of the pitch shifters.
    fn chorus() -> Self {
        Self {
            even: true,
            ..Self::default()
        }
    }
}

/// Chorus, ChorusEnsemble and Ensemble record single-precision frames,
/// accumulating each tap in double precision.
#[derive(Debug)]
pub struct ChorusLine<const SPAN: usize> {
    line: History<[f32; 2], SPAN>,
    emphasis: Emphasis,
}

impl<const SPAN: usize> Default for ChorusLine<SPAN> {
    fn default() -> Self {
        Self {
            line: Default::default(),
            emphasis: Emphasis::chorus(),
        }
    }
}

impl<const SPAN: usize> ChorusLine<SPAN> {
    pub fn reset(&mut self) {
        self.line.reset();
        self.emphasis = Emphasis::chorus();
    }
    pub fn record(&mut self, dry: [f64; 2], brightness: f64) -> [f64; 2] {
        let input = self.emphasis.apply(dry, brightness);
        self.line.push(input.map(|x| x as f32));
        input
    }
    /// Accumulate the weighted terms separately in double precision.
    /// The curvature correction is rounded to single precision first.
    #[inline]
    pub fn add(&self, sum: &mut [f64; 2], delay: f64) {
        let index = delay.floor() as usize;
        let fraction = delay.fract();
        let taps = [index, index + 1, index + 2].map(|i| self.line.at(i));
        for (ch, value) in sum.iter_mut().enumerate() {
            let [a, b, c] = taps.map(|frame| frame[ch]);
            *value += f64::from(a) * (1.0 - fraction);
            *value += f64::from(b);
            *value += f64::from(c) * fraction;
            *value -= f64::from((a - b - (b - c)) / 50.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modulated_taps_read_the_current_write_across_the_seam() {
        let mut line = ModulatedDelay::<4>::default();
        for i in 1..=5 {
            line.record([f64::from(i), -f64::from(i)]);
        }
        assert_eq!(line.tap(0.5), [8.0, -8.0]);
        assert_eq!(line.tap(1.0), [7.0, -7.0]);
        line.reset();
        assert_eq!(line.tap(1.0), [0.0; 2]);
    }
    #[test]
    fn chorus_taps_read_the_newest_frame_across_wrap() {
        let mut line = ChorusLine::<4>::default();
        for _ in 0..2 {
            let mut fresh = [0.; 2];
            line.add(&mut fresh, 0.);
            assert_eq!(fresh, [0.; 2]);
            for value in [1., 2., 3., 4., 5.] {
                line.record([value, -value], 0.);
            }
            let mut current = [0.; 2];
            line.add(&mut current, 0.);
            assert_eq!(current, [9., -9.]);
            let mut older = [0.; 2];
            line.add(&mut older, 1.);
            assert_eq!(older, [7., -7.]);
            line.reset();
        }
    }
}
