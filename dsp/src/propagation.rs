//! Shared nonlinear delay and distance stages.
#[derive(Debug)]
pub struct Discontinuity<const LENGTH: usize = 90> {
    history: [f64; LENGTH],
    write: usize,
    position: f64,
}

impl<const LENGTH: usize> Default for Discontinuity<LENGTH> {
    fn default() -> Self {
        const { assert!(LENGTH >= 2) };
        Self {
            history: [0.0; LENGTH],
            write: 1,
            position: 0.0,
        }
    }
}

impl Discontinuity {
    pub fn gain(control: f32, sample_rate: f64) -> f64 {
        let reference = f64::from(control) * 70.0 + 70.0;
        7.5e-08 * 10.0f64.powf(reference / 20.0) * crate::math::scale(sample_rate)
    }
}

impl<const LENGTH: usize> Discontinuity<LENGTH> {
    /// Stop at one revolution. Discontapeity drives this tap directly,
    /// whereas the shorter console and room delays limit their input first.
    pub fn process(&mut self, input: f64) -> f64 {
        self.history[self.write] = input;
        self.position = (self.position * 0.5 + (input * (input * 0.25 - 0.5) * 0.5).abs()).min(1.0);
        let offset = self.position * LENGTH as f64;
        let fraction = offset - offset.floor();
        let first = (self.write + LENGTH - offset as usize) % LENGTH;
        let second = (first + LENGTH - 1) % LENGTH;
        self.write = (self.write + 1) % LENGTH;
        self.history[first] * (1.0 - fraction) + self.history[second] * fraction
    }
}

#[derive(Default, Debug)]
pub struct FastDistance {
    position: [f32; 4],
    velocity: [f32; 4],
}

impl FastDistance {
    pub fn process(&mut self, input: f64, distance: f32, precision: crate::Precision) -> f64 {
        let rate = distance * 0.875;
        let first = self.position[0];
        let old = self.velocity[0];
        self.velocity[0] = if precision.is_single() {
            rate * (input as f32 * 0.5 - first - old) + old
        } else {
            (f64::from(rate) * (input * 0.5 - f64::from(first) - f64::from(old)) + f64::from(old))
                as f32
        };
        for (pair, v) in self.position.windows(2).zip(&mut self.velocity[1..]) {
            *v += distance * (pair[0] - pair[1] - *v);
        }
        self.position[0] += rate * self.velocity[0];
        for (p, v) in self.position[1..].iter_mut().zip(&self.velocity[1..]) {
            *p += distance * v;
        }
        f64::from(self.position[2] + self.position[3])
    }
}

/// Backward-moving stereo history. Two copies keep a three-point read
/// contiguous across the wrap. Slot zero is reserved for ChorusEnsemble.
#[derive(Debug)]
struct Mirrored<T, const SPAN: usize> {
    samples: Box<[[T; 2]]>,
    cursor: usize,
}
impl<T: Copy + Default, const SPAN: usize> Default for Mirrored<T, SPAN> {
    fn default() -> Self {
        Self {
            samples: vec![[T::default(); 2]; SPAN * 2 + 1].into_boxed_slice(),
            cursor: 0,
        }
    }
}
impl<T: Copy + Default, const SPAN: usize> Mirrored<T, SPAN> {
    fn reset(&mut self) {
        self.samples.fill([T::default(); 2]);
        self.cursor = 0;
    }
    fn record(&mut self, frame: [T; 2]) {
        self.cursor = if self.cursor <= 1 {
            SPAN
        } else {
            self.cursor - 1
        };
        self.samples[self.cursor] = frame;
        self.samples[self.cursor + SPAN] = frame;
    }
}

/// Double-precision delay for ADT and Vibrato. Both read the same
/// curved tap. ADT applies voice levels and Vibrato halves the result.
#[derive(Default, Debug)]
pub struct ModulatedDelay<const SPAN: usize>(Mirrored<f64, SPAN>);

impl<const SPAN: usize> ModulatedDelay<SPAN> {
    pub fn reset(&mut self) {
        self.0.reset();
    }
    pub fn record(&mut self, input: [f64; 2]) {
        self.0.record(input);
    }
    pub fn tap(&self, delay: f64) -> [f64; 2] {
        std::array::from_fn(|ch| {
            curved_tap(delay, |index| self.0.samples[self.0.cursor + index][ch])
        })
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

    // The mirrored chorus starts one tick ahead of the pitch shifters.
    fn chorus() -> Self {
        Self {
            even: true,
            ..Self::default()
        }
    }
}

/// A stereo chorus writes one pair of single-precision samples per tick.
/// The second copy lets each three-point tap cross the wrap without a branch.
/// Taps are relative to the most recent write, except in ChorusEnsemble,
/// which samples from the next write position before it wraps.
#[derive(Debug)]
pub struct ChorusLine<const SPAN: usize> {
    line: Mirrored<f32, SPAN>,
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
        self.line.record(input.map(|x| x as f32));
        input
    }
    pub fn current(&self) -> ChorusTaps<'_> {
        ChorusTaps(&self.line.samples[self.line.cursor..])
    }
    pub fn next_slot(&self) -> ChorusTaps<'_> {
        // Until the first write the reserved slot is already silent.
        ChorusTaps(&self.line.samples[self.line.cursor.saturating_sub(1)..])
    }
}

#[derive(Debug)]
pub struct ChorusTaps<'a>(&'a [[f32; 2]]);
impl ChorusTaps<'_> {
    /// Accumulate the weighted terms separately in double precision.
    /// The curvature correction is rounded to single precision first.
    #[inline]
    pub fn add(&self, sum: &mut [f64; 2], delay: f64) {
        let index = delay.floor() as usize;
        let fraction = delay - delay.floor();
        for (ch, value) in sum.iter_mut().enumerate() {
            let a = self.0[index][ch];
            let b = self.0[index + 1][ch];
            let c = self.0[index + 2][ch];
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
    fn driven_delay_stops_at_one_turn() {
        let mut delay = Discontinuity::<256>::default();
        for x in [1000.0, -500.0, 20.0] {
            assert_eq!(delay.process(x), x);
        }
        assert_eq!(delay.position, 1.0);
    }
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
    fn chorus_heads_straddle_the_write_and_survive_wrap() {
        let mut line = ChorusLine::<4>::default();
        for _ in 0..2 {
            let mut fresh = [0.0; 2];
            line.next_slot().add(&mut fresh, 0.0);
            assert_eq!(fresh, [0.0; 2]);
            for value in [1.0, 2.0, 3.0, 4.0, 5.0] {
                line.record([value, -value], 0.0);
            }
            let mut current = [0.0; 2];
            let mut next = [0.0; 2];
            line.current().add(&mut current, 0.0);
            line.next_slot().add(&mut next, 1.0);
            assert_eq!(current, [9.0, -9.0]);
            assert_eq!(next, current);
            line.reset();
            assert!(line.line.samples.iter().all(|frame| *frame == [0.0; 2]));
        }
    }
}
