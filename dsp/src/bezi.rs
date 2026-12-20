//! The linked peak detector used by BeziComp and its mono counterpart.

#[derive(Debug, Copy, Clone)]
pub struct Compression {
    threshold: f64,
    makeup: f64,
    step: f64,
    wet: f64,
    rate: f64,
}

impl Compression {
    pub fn new([amount, speed, wet]: [f32; 3], sample_rate: f64) -> Self {
        let threshold = f64::from(amount).powf(2.0) * 64.0;
        let step = (f64::from(speed).powf(6.0) + 0.0001).min(1.);
        Self {
            threshold,
            makeup: (threshold + 1.0).sqrt(),
            step,
            wet: f64::from(wet),
            rate: sample_rate,
        }
    }

    #[inline]
    pub fn apply(&self, dry: f64, gain: f64) -> f64 {
        let compressed = dry * gain * self.makeup;
        if self.wet < 1.0 {
            compressed * self.wet + dry * (1.0 - self.wet)
        } else {
            compressed
        }
    }
}

/// A common gain for the original stereo BeziComp or the mono AU.
pub type TimedEnvelope = TimedEnvelopes<1>;

/// Sample the signed input before peak detection. Short control cycles
/// can cover just two samples, so interpolating absolute peaks or the
/// resulting gain alone biases the remaining signal toward silence.
/// A mono pair shares its phase and analysis clock. Each detector has
/// independent control points and its own high-band return gain.
#[derive(Debug)]
pub struct TimedEnvelopes<const D: usize> {
    phase: Phase,
    points: [Points; D],
    clock: crate::resample::Parallel<Compression>,
    program: crate::resample::GainReturn<D>,
}

impl<const D: usize> Default for TimedEnvelopes<D> {
    fn default() -> Self {
        Self::prepared(crate::Preparation::default())
    }
}

impl<const D: usize> TimedEnvelopes<D> {
    pub fn prepared(c: crate::Preparation) -> Self {
        Self {
            phase: Phase::default(),
            points: [Points::default(); D],
            clock: crate::resample::Parallel::prepared(c),
            program: Default::default(),
        }
    }
    /// Retain the converter's initialized tables when the host stops.
    pub fn reset(&mut self) {
        self.clock.reset();
        self.phase = Phase::default();
        self.points = [Points::default(); D];
        self.program = Default::default();
    }

    pub fn latency(rate: f64) -> u32 {
        crate::resample::full_window_latency(rate) + crate::clip::TimedClipOnly2::latency(rate)
    }

    #[inline]
    fn gains(&mut self, input: [f64; 2], settings: &Compression) -> [f64; D] {
        let tick = self.phase.advance(settings.step);
        std::array::from_fn(|i| {
            let peak = if D == 1 {
                crate::math::peak(input)
            } else {
                crate::math::peak([input[i]])
            };
            self.points[i].gain(peak, tick, settings.threshold)
        })
    }

    #[inline]
    pub fn frame<const N: usize>(&mut self, dry: [f64; N], settings: &Compression) -> [f64; N] {
        const {
            assert!(N == 1 || N == 2);
            assert!(D == 1 || D == N);
        }
        self.program.prepare(&mut self.clock, settings.rate);
        let dry = [dry[0], if N == 1 { 0. } else { dry[1] }];
        let channel = |i: usize| if D == 1 { 0 } else { i };
        if settings.rate == 44100. {
            let gains = self.gains(dry, settings);
            return std::array::from_fn(|i| settings.apply(dry[i], gains[channel(i)]));
        }
        if let Some((input, parameters)) = self.clock.capture(dry, dry, *settings) {
            let gains = self.gains(input, &parameters);
            let wet: [f64; N] =
                std::array::from_fn(|i| parameters.apply(input[i], gains[channel(i)]));
            self.program.push(
                &mut self.clock,
                input,
                wet,
                gains.map(|gain| parameters.apply(1., gain)),
            );
        }
        self.program.output(&self.clock)
    }
}

/// A bank of synchronized detectors advances the clock once, then
/// integrates each independent peak at the same point on the curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Phase(f64);
impl Default for Phase {
    fn default() -> Self {
        // Prime the first control point on the very first input sample.
        Self(1.)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Tick {
    step: f64,
    t: f64,
    wrap: bool,
}

impl Phase {
    #[inline]
    pub fn advance(&mut self, step: f64) -> Tick {
        self.0 += step;
        let wrap = self.0 > 1.;
        if wrap {
            self.0 -= 1.;
        }
        Tick {
            step,
            t: self.0,
            wrap,
        }
    }
}

#[derive(Debug, Default, Copy, Clone)]
pub struct Points {
    oldest: f64,
    middle: f64,
    newest: f64,
    sum: f64,
}

impl Points {
    #[inline]
    fn gain(&mut self, peak: f64, tick: Tick, threshold: f64) -> f64 {
        1.0 - (self.track(peak, tick) * threshold).min(1.0)
    }
    #[inline]
    pub fn track(&mut self, peak: f64, tick: Tick) -> f64 {
        self.sum += peak * tick.step;
        if tick.wrap {
            self.oldest = self.middle;
            self.middle = self.newest;
            self.newest = std::mem::take(&mut self.sum);
        }
        // Blend the quadratic Bézier curve with its middle control point.
        let t = tick.t;
        let early = self.oldest * (1.0 - t) + self.middle * t;
        let late = self.middle * (1.0 - t) + self.newest * t;
        (self.middle + early * (1.0 - t) + late * t) * 0.5
    }
}

#[derive(Debug, Default, Copy, Clone)]
pub struct Envelope {
    points: Points,
    phase: Phase,
}

impl Envelope {
    #[inline]
    pub fn gain(&mut self, peak: f64, settings: &Compression) -> f64 {
        self.points
            .gain(peak, self.phase.advance(settings.step), settings.threshold)
    }

    /// Follow the peak before applying the effect's gain curve.
    #[inline]
    pub fn track(&mut self, peak: f64, step: f64) -> f64 {
        self.points.track(peak, self.phase.advance(step))
    }
}

/// Integrate a peak into neighbouring Bézier points when the control
/// interval is not a whole number of audio frames. Whole-frame intervals
/// retain Envelope's original strict wrap and first sample.
#[derive(Debug, Default)]
pub struct FractionalEnvelope {
    curve: Envelope,
    pending: f64,
}

impl FractionalEnvelope {
    #[inline]
    pub fn track(&mut self, peak: f64, step: f64) -> f64 {
        // The original includes the first frame *past* each boundary.
        // On a partial crossing the next frame completes that point.
        let mut rest = peak;
        if self.pending > 0. {
            let portion = self.pending * peak;
            self.curve.points.newest += portion * step;
            rest -= portion;
            self.pending = 0.;
        }
        let level = self.curve.track(rest, step);
        if self.curve.phase.0 < step {
            self.pending = 1. - self.curve.phase.0 / step;
        }
        level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fractional_detector_keeps_whole_intervals_and_their_neighbours() {
        for frames in [1, 2, 4, 16, 64, 512] {
            let step = 1.0_f64 / f64::from(frames);
            let mut exact = Envelope::default();
            let mut candidates = [step.next_down(), step, step.next_up().min(1.)]
                .map(|s| (s, FractionalEnvelope::default()));
            for i in 0..4096 {
                let x = (f64::from(i) * 0.583).sin().abs();
                let expected = exact.track(x, step);
                for (speed, envelope) in &mut candidates {
                    let actual = envelope.track(x, *speed);
                    if *speed == step {
                        assert_eq!(actual, expected);
                    } else {
                        assert!(
                            (actual - expected).abs() < 1e-9,
                            "{frames} {i}: {actual} vs {expected}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn intervening_frames_do_not_advance_the_design_envelope() {
        for rate in [44_100, 48_000, 88_200, 96_000, 176_400, 192_000] {
            let hz = f64::from(rate);
            let settings = Compression::new([0.21, 0.87, 1.], hz);
            let mut timed = TimedEnvelope::default();
            let mut reference = Envelope::default();
            let half = crate::resample::full_window_latency(hz) / 2;
            for i in 0..4096_u32 {
                let x = (f64::from(i) * 0.041).sin();
                timed.frame([x, -x], &settings);
                // A tick is due exactly when the 44.1 kHz design phase
                // wraps after the analysis window fills.
                if i >= half && (i - half) * 44100 % rate < 44100 {
                    reference.gain(x.abs(), &settings);
                }
                assert_eq!(timed.phase, reference.phase);
            }
        }
    }

    #[test]
    fn separate_envelopes_keep_independent_program_and_gain_returns() {
        let mut pair = TimedEnvelopes::<2>::default();
        let mut mono = [TimedEnvelope::default(), TimedEnvelope::default()];
        for rate in [44_100., 44_101., 48_000., 47_952.048, 96_000., 192_000.] {
            for i in 0..4096 {
                if i == 3072 {
                    pair.reset();
                    for channel in &mut mono {
                        channel.reset();
                    }
                }
                let speed = (i % 64) as f32 / 63.;
                let settings =
                    Compression::new([0.85, speed, if i % 500 < 400 { 1. } else { 0.5 }], rate);
                let x = (f64::from(i) * 0.07).cos();
                let input = if i < 2048 {
                    [x, -0.]
                } else {
                    [-x * 0.001, x * 3.]
                };
                let expected: [f64; 2] =
                    std::array::from_fn(|j| mono[j].frame([input[j]], &settings)[0]);
                assert_eq!(
                    pair.frame(input, &settings).map(f64::to_bits),
                    expected.map(f64::to_bits)
                );
            }
        }
    }

    #[test]
    fn gain_reduction_covers_the_native_band_and_the_design_band() {
        for rate in [
            44_100., 44_101., 48_000., 88_200., 96_000., 176_400., 192_000.,
        ] {
            for wet in [0., 0.5, 1.] {
                let settings = Compression::new([0.75, 0.86, wet], rate);
                let mut compressor = TimedEnvelope::default();
                let lag = crate::resample::full_window_latency(rate);
                let signal =
                    |i: u32| 0.625 + (std::f64::consts::TAU * 0.43 * f64::from(i)).sin() * 0.125;
                for i in 0..2048 {
                    let x = signal(i);
                    let frame = compressor.frame([x, -x], &settings);
                    if i >= 1024 {
                        let expected = signal(i - lag) * (1. - f64::from(wet));
                        assert!(
                            (frame[0] - expected).abs().max((frame[1] + expected).abs()) < 1e-12,
                            "{rate} Hz {wet} wet at {i}: {frame:?} should be ±{expected}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn envelope_rolls_over_only_after_the_end_of_the_cycle() {
        let mut envelope = Envelope::default();
        let settings = Compression {
            threshold: 1.0,
            step: 0.5,
            makeup: 1.0,
            wet: 1.0,
            rate: 44_100.,
        };
        assert_eq!(envelope.gain(1.0, &settings), 0.9375);
        assert_eq!(envelope.gain(0.0, &settings), 0.75);
        assert_eq!(envelope.gain(0.0, &settings), 0.625);
    }
}
