//! Delay taps, pre-emphasis and sweep phases for chorus and pitch modulation.
use super::History;
use crate::{noise, ramp};
use std::f64::consts::TAU;

/// The original interpolation needs two *design* taps. Allow seven
/// host frames of support on each side of a fractional tap, even at
/// zero depth. Integer ratios read the original taps with no latency.
pub fn playback_latency(rate: f64) -> u32 {
    if (rate / 44100.).fract() == 0. { 0 } else { 7 }
}

/// Interpolate only the trajectory of a random-speed moving head.
/// The original time grid determines random draws, acceleration and
/// wrap decisions. Record and read the actual audio at the host rate.
#[derive(Debug, Default)]
pub struct Playback<const N: usize> {
    history: super::Recording<[f64; 2], N>,
    interval: crate::clock::Interval,
    seeds: noise::Stereo,
    previous: [f64; 2],
    current: Option<[f64; 2]>,
    aligned: [([f64; 2], f64); 7],
    write: usize,
    rate: f64,
}

impl<const N: usize> Playback<N> {
    pub fn reset(&mut self) {
        self.history.reset();
        self.interval = Default::default();
        self.seeds = Default::default();
        self.current = None;
        self.rate = 0.;
    }
    // This is an integer tap on the design grid. Avoid adding the
    // rolloff of a second short interpolator to the tape's deliberate
    // two-point blur. Keep a centered window for every non-integer age.
    #[inline]
    fn at(&self, frames: f64, ch: usize) -> f64 {
        // Lagrange denominators, (-1)^(15-i) / (i! (15-i)!).
        const WEIGHTS: [f64; 16] = {
            let mut w = [0.; 16];
            w[0] = -1. / 1_307_674_368_000.;
            let mut i = 1;
            while i < 16 {
                w[i] = -w[i - 1] * (16 - i) as f64 / i as f64;
                i += 1;
            }
            w
        };
        if frames.fract() == 0. {
            return self.history.at(frames as usize)[ch];
        }
        let first = frames as usize - 7;
        let x = frames - first as f64;
        let mut prefix = [1.; 16];
        for i in 1..16 {
            prefix[i] = prefix[i - 1] * (x - (i - 1) as f64);
        }
        let mut suffix = 1.;
        let mut sum = 0.;
        for i in (0..16).rev() {
            let weight = prefix[i] * suffix * WEIGHTS[i];
            sum += self.history.at(first + i)[ch] * weight;
            suffix *= x - i as f64;
        }
        sum
    }
    #[inline]
    pub fn process(
        &mut self,
        input: [f64; 2],
        rate: f64,
        wet: f64,
        offset: impl FnOnce(&noise::Stereo) -> [f64; 2],
    ) -> [f64; 2] {
        if rate != self.rate {
            self.history.reset();
            self.aligned.fill(([0.; 2], 0.));
            self.write = 0;
            self.rate = rate;
        }
        self.history.push(input);
        let mut left = 0.;
        if let Some(current) = self.current {
            if self.interval.advance(rate) {
                self.previous = current;
                self.current = Some(offset(&self.seeds));
                self.seeds.advance();
            }
            left = self.interval.remaining();
        } else {
            self.current = Some(offset(&self.seeds));
            self.seeds.advance();
        }
        let current = self.current.expect("the first frame initializes the head");
        let scale = rate / 44100.;
        let lag = playback_latency(rate) as usize;
        let offsets =
            std::array::from_fn(|ch| current[ch] + left * (self.previous[ch] - current[ch]));
        let (ages, wet) = if lag == 0 {
            (offsets, wet)
        } else {
            let pair = std::mem::replace(&mut self.aligned[self.write], (offsets, wet));
            self.write = (self.write + 1) % 7;
            pair
        };
        let dry = self.history.at(lag);
        std::array::from_fn(|ch| {
            let age = ages[ch];
            let point = age.floor();
            let a = self.at(point * scale + lag as f64, ch);
            let b = self.at((point + 1.) * scale + lag as f64, ch);
            let fraction = age.fract();
            let out = a * (1. - fraction) + b * fraction;
            dry[ch] * (1. - wet) + out * wet
        })
    }
}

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
pub struct ModulatedDelay<const SPAN: usize>(super::Recording<[f64; 2], SPAN>);

impl<const SPAN: usize> ModulatedDelay<SPAN> {
    pub fn reset(&mut self) {
        self.0.reset();
    }
    pub fn record(&mut self, input: [f64; 2]) {
        self.0.push(input);
    }
    pub fn tap(&self, delay: f64) -> [f64; 2] {
        self.tap_on(delay, &super::AudioGrid::new(44100.))
    }
    pub fn tap_on(&self, delay: f64, grid: &super::AudioGrid) -> [f64; 2] {
        let base = delay.floor();
        let fraction = delay - base;
        let i = base as usize;
        let [a, b, c] = [i, i + 1, i + 2].map(|index| grid.moving(index));
        std::array::from_fn(|ch| {
            curved_tap(
                fraction,
                [&a, &b, &c].map(|tap| tap.read(|age| self.0.at(age)[ch])),
            )
        })
    }
}

/// Three adjacent samples with the original curvature correction.
#[inline]
pub(crate) fn curved_tap(fraction: f64, [a, b, c]: [f64; 3]) -> f64 {
    a * (1.0 - fraction) + b + c * fraction - (a - b - (b - c)) / 50.0
}

/// Scale used by the integer pitch and chorus delays.
pub const TAP_SCALE: f64 = 8_388_352.0;

/// Sum a curved tap before its final division by two. The pitch
/// readers truncate that division and StereoChorus keeps the fraction.
/// Widen first so opposite limits cannot wrap the curvature correction.
#[inline]
pub fn integer_tap_sum(fraction: f64, [a, b, c]: [i32; 3]) -> i64 {
    let curve = (i64::from(a) - 2 * i64::from(b) + i64::from(c)) / 50;
    let first = (f64::from(a) * (1.0 - fraction)) as i64;
    let last = (f64::from(c) * fraction) as i64;
    first + i64::from(b) + last - curve
}

/// The two alternating accumulators carry opposite signs. Updating them
/// from the same preceding frame cancels their common DC component and
/// needs only one difference per channel.
#[derive(Debug, Default)]
pub struct Emphasis {
    previous: [f64; 2],
    correction: [f64; 2],
}

impl Emphasis {
    pub fn process(&mut self, dry: [f64; 2]) -> [f64; 2] {
        self.apply(dry, 1.0, 1.0)
    }

    pub fn apply(&mut self, dry: [f64; 2], brightness: f64, scale: f64) -> [f64; 2] {
        // At full brightness, gain ranges from 1 at DC to (1+a)/(1-a)
        // at Nyquist. Limit the signal entering the delay line to 8x.
        // Bilinear rate conversion of (z^-1 - 1) / (1 + 7/9 z^-1).
        // The zero stays at DC and the Nyquist gain remains bounded.
        let gain = 9. * scale / (8. + scale);
        let decay = (8. - scale) / (8. + scale);
        std::array::from_fn(|ch| {
            let change = (self.previous[ch] - dry[ch]) * gain;
            self.previous[ch] = dry[ch];
            self.correction[ch] = crate::noise::flush_tiny(change - self.correction[ch] * decay);
            dry[ch] + self.correction[ch] * brightness
        })
    }
}

/// Chorus, ChorusEnsemble and Ensemble record single-precision frames,
/// accumulating each tap in double precision.
#[derive(Debug, Default)]
pub struct ChorusLine<const SPAN: usize> {
    line: History<[f32; 2], SPAN>,
    emphasis: Emphasis,
}

impl<const SPAN: usize> ChorusLine<SPAN> {
    pub fn reset(&mut self) {
        self.line.reset();
        self.emphasis = Emphasis::default();
    }
    pub fn record(&mut self, dry: [f64; 2], brightness: f64, scale: f64) -> [f64; 2] {
        let input = self.emphasis.apply(dry, brightness, scale);
        self.line.push(input.map(|x| x as f32));
        input
    }
    /// The first moment of the three interpolation weights is offset
    /// plus half a sample. Scale that whole time, including the half.
    pub fn tap(&self, sum: &mut [f64; 2], offset: f64, scale: f64) {
        self.add(sum, offset * scale + (scale - 1.) * 0.5);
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

/// The alternating emphasis and three-sample tap form one response.
/// Keep their separation on the design grid. The longest tap plus two
/// interpolation neighbors fits 8192 frames at 44.1 kHz.
#[derive(Debug, Default)]
pub struct ChorusDirect;
impl<const N: usize> crate::resample::Direct<N> for ChorusDirect {
    fn admit(input: [f64; 2]) -> [f64; 2] {
        input.map(noise::float_history_sample)
    }
    fn direct(input: [f64; 2], p: &[f32; N]) -> [f64; 2] {
        input.map(|x| x * (1. - f64::from(p[N - 1])))
    }
}

#[derive(Debug)]
pub struct Chorus<const MULTI: bool> {
    delay: ChorusLine<8192>,
    phase: f64,
    taps: ramp::Crossfade<[f64; 2]>,
    controls: ramp::Controls<2>,
    noise: noise::Stereo,
}

impl<const MULTI: bool> Default for Chorus<MULTI> {
    fn default() -> Self {
        Self {
            delay: Default::default(),
            phase: std::f64::consts::FRAC_PI_2,
            taps: Default::default(),
            controls: Default::default(),
            noise: Default::default(),
        }
    }
}

impl<const MULTI: bool> crate::Kernel<3> for Chorus<MULTI> {
    fn reset(&mut self) {
        self.delay.reset();
        self.phase = std::f64::consts::FRAC_PI_2;
        self.taps = Default::default();
        self.controls = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [speed, range, wet] = params.map(f64::from);
        let scale = 1.;
        let power = if MULTI { 3. } else { 4. };
        let speed = speed.powf(power) * 0.001 / scale;
        let range = range.powf(power) * 8176. * if MULTI { 0.12 } else { 0.499 };
        let taps = [range, range * wet];
        for (l, r) in left.iter_mut().zip(right) {
            let [step, mix] = self.controls.follow([speed, wet], rate);
            let dry = self.noise.float_history_input(*l, *r);
            self.delay.record(dry, mix, scale);
            let echo = self.taps.render(taps, rate, |[range, depth]| {
                let mut sum = [0.; 2];
                if MULTI {
                    for phase in [0., 1., 2., 3.] {
                        let offset = range * (phase + 1.) + depth * (self.phase + phase).sin();
                        // The four taps start one slot ahead of the write.
                        self.delay.tap(&mut sum, (offset - 1.).max(0.), scale);
                    }
                    sum.map(|x| x * 0.125)
                } else {
                    self.delay
                        .tap(&mut sum, range + depth * self.phase.sin(), scale);
                    sum.map(|x| x * 0.5)
                }
            });
            advance_phase(&mut self.phase, step);
            [*l, *r] = self.noise.output(echo, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternating_input_stays_bounded_and_leaves_no_dc() {
        let mut filter = Emphasis::default();
        let mut output = [0.0; 2];
        for i in 0..4096 {
            let x = if i % 2 == 0 { 0.125 } else { -0.125 };
            output = filter.process([x, 0.0]);
            assert!(output[0].abs() <= 1.0);
            assert_eq!(output[1], 0.0);
        }
        assert!(output[0] > 0.999);
        for _ in 0..256 {
            output = filter.process([0.0; 2]);
        }
        assert_eq!(output, [0.0; 2]);
        assert_eq!(filter.correction, [0.0; 2]);
    }

    #[test]
    fn constant_input_settles_to_unity_at_any_brightness() {
        for weight in [0.0, 0.5, 1.0] {
            let mut filter = Emphasis::default();
            let input = [0.25, -0.125];
            for _ in 0..256 {
                filter.apply(input, weight, 1.);
            }
            assert_eq!(filter.apply(input, weight, 1.), input);
            assert_eq!(filter.correction, [0.0; 2]);
        }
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
    fn chorus_taps_read_the_newest_frame_across_wrap() {
        let mut line = ChorusLine::<4>::default();
        for _ in 0..2 {
            let mut fresh = [0.; 2];
            line.add(&mut fresh, 0.);
            assert_eq!(fresh, [0.; 2]);
            for value in [1., 2., 3., 4., 5.] {
                line.record([value, -value], 0., 1.);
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
