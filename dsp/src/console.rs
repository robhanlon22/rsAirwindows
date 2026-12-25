//! Shared console stages. Transfer curves stay independent of the host,
//! so a processor can put a fader or an ultrasonic filter on either side.
pub mod buss;
pub mod channel;
pub(crate) mod compressor;
pub mod curve;
pub mod desk;
pub mod h;
pub mod m;
pub mod mackity;
#[cfg(feature = "meters")]
pub mod meter;
#[cfg(not(feature = "meters"))]
/// Identity tap for builds that have no native editor.
pub mod meter {
    /// Pass the signal through unchanged.
    #[inline]
    pub fn sample<const N: usize>(frame: [f64; N]) -> [f64; N] {
        frame
    }
}
pub mod purest;
pub mod r;
pub mod strip;
pub mod x;
pub mod x2;
pub mod x3;

/// H, X and X2 have feedback spanning multiple sections. Ramp edits
/// before sampling those controls on the common 96 kHz grid, leaving
/// discrete trims on a separate gain ramp.
pub type LinkedStrip<T, const N: usize, const MASK: u64, const THRESHOLD: u64, R = ()> =
    crate::ramp::Continuous<
        crate::resample::Calibrated<T, N, R, 96000>,
        N,
        MASK,
        crate::ramp::AfterQuiet<THRESHOLD, MASK, true>,
    >;

pub type Strip<T, const N: usize, const MASK: u64, R = ()> =
    crate::ramp::Retraced<crate::resample::Calibrated<T, N, R, 96000>, N, MASK>;

use crate::ramp::engagement;

/// The preamp already has an 8x soft knee. Limit only the overshoot
/// introduced by interpolating between samples near its 16x ceiling.
#[derive(Debug, Default)]
pub struct Preamp;
impl<const N: usize> crate::resample::Direct<N> for Preamp {
    const ZERO_DRY: bool = true;

    fn direct(_: [f64; 2], _: &[f32; N]) -> [f64; 2] {
        [0.; 2]
    }
    fn finish(output: [f64; 2]) -> [f64; 2] {
        output.map(|x| x.clamp(-16., 16.))
    }
}

/// The clean and oversampled driver share Mackity's input law and curve.
pub fn mackity_gain(drive: f64) -> f64 {
    let gain = drive * 10.0;
    gain * gain
}

pub fn mackity_saturate(sample: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0);
    x - x.powf(5.0) * 0.1768
}

/// Snap each interpolation cycle to a whole number of samples. The
/// control and detector clocks share this rule but advance independently.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    step: f64,
    end: f64,
}
impl Timing {
    fn new(speed: f64) -> Self {
        let steps = if speed > 1e-6 {
            (1.0 / speed).trunc()
        } else {
            999999.0
        };
        let step = 0.99999999 / steps;
        Self {
            step,
            end: 1.0 - step * (steps / (steps + 1.0)),
        }
    }

    fn smoothing(scale: f64, smooth: f64) -> Self {
        Self::new((((1.0 - smooth) * 0.25).powf(3.0) / scale).max(1e-5))
    }

    fn tick(self, phase: &mut f64) -> bool {
        *phase += self.step;
        if *phase > self.end {
            *phase = 0.0;
            true
        } else {
            false
        }
    }
}

/// Console4, Console5 and PD ramp toward a new gain more slowly when
/// controls keep moving. Console7 uses a shorter, fixed ramp.
#[derive(Debug, Clone, Copy)]
pub struct Chase<const MINIMUM: u16 = 350> {
    elapsed: f64,
    decay: f64,
    target: f64,
    current: f64,
    speed: f64,
}

impl<const MINIMUM: u16> Default for Chase<MINIMUM> {
    fn default() -> Self {
        Self {
            target: -1.0,
            current: -1.0,
            speed: f64::from(MINIMUM),
            elapsed: 1.,
            decay: 0.9999,
        }
    }
}

impl Chase {
    pub(crate) fn advance_bounded(&mut self, max_ratio: f64) {
        let ceiling = self.current * max_ratio;
        self.current = self.advance().min(ceiling);
    }

    pub(crate) fn value(&self) -> f64 {
        self.current
    }

    pub(crate) fn at_minimum_speed(&self) -> bool {
        self.speed == 350.
    }

    pub(crate) fn settled(mut self) -> bool {
        self.at_minimum_speed() && self.current == self.advance()
    }

    pub(crate) fn snap(&mut self) {
        self.current = self.target;
    }

    pub fn set(&mut self, target: f64) {
        self.set_at(target, 44_100., 44_100.);
    }

    /// Preserve the original gain chase and its changing time constant
    /// without delaying or converting audio.
    pub fn set_at(&mut self, target: f64, host_rate: f64, design_rate: f64) {
        let elapsed = design_rate / host_rate;
        if elapsed != self.elapsed {
            self.elapsed = elapsed;
            self.decay = 0.9999_f64.powf(elapsed);
        }
        self.retarget(target, self.target != target, 2500.);
    }
}

impl Chase<64> {
    pub fn set_fader(&mut self, target: f64) {
        // Preserve the fastest original setting, independent of buffer length.
        self.retarget(target, false, 64.);
    }
}

impl<const MINIMUM: u16> Chase<MINIMUM> {
    fn retarget(&mut self, target: f64, moving: bool, ceiling: f64) {
        if moving {
            self.speed *= 2.0;
        }
        self.speed = self.speed.min(ceiling);
        if self.current < 0.0 {
            self.current = target;
        }
        self.target = target;
    }

    pub fn advance(&mut self) -> f64 {
        if self.elapsed == 1. {
            self.speed = (self.speed * 0.9999 - 0.01).max(f64::from(MINIMUM));
            self.current = (self.current * self.speed + self.target) / (self.speed + 1.0);
        } else {
            // speed' = 0.9999 * speed - 0.01 has fixed point -100.
            self.speed = ((self.speed + 100.) * self.decay - 100.).max(f64::from(MINIMUM));
            if self.current != self.target {
                // 1-(1-x)^t through fifth order. Here x <= 1/351,
                // so the omitted terms are below double epsilon.
                let x = 1. / (self.speed + 1.);
                let t = self.elapsed;
                let mut weight = 1.;
                for k in [4., 3., 2., 1.] {
                    weight = 1. + x * (k - t) / (k + 1.) * weight;
                }
                self.current += (self.target - self.current) * (t * x * weight);
            }
        }
        self.current
    }
}

/// Direct form I retains the input and output delays. Transposed form II
/// has different rounding.
#[derive(Debug, Default, Clone)]
pub struct Lowpass {
    coefficients: crate::filters::Coefficients,
    history: crate::filters::limits::Direct,
}
impl Lowpass {
    /// A fixed cutoff in Hz still moves relative to the sample rate.
    /// Carry the current tail into the new filter before the next block.
    pub fn tune(&mut self, cutoff: f64, resonance: f64) {
        let previous = self.coefficients;
        self.coefficients =
            crate::filters::Coefficients::tune::<crate::filters::Lowpass>(cutoff, resonance);
        if previous.feedforward[0] != 0. {
            self.history.retune(previous, self.coefficients, 1.);
        }
    }

    /// Suspend both delay pairs with the cutoff that generated them.
    pub fn release(&mut self, quiet: [usize; 2]) {
        self.history.release(self.coefficients, quiet);
    }

    /// Below the operating rate the ultrasonic stage is absent. Retire
    /// its tail once, so it cannot play when the stage returns.
    pub fn bypass(&mut self) {
        if self.coefficients.feedforward[0] != 0.0 {
            *self = Self::default();
        }
    }

    #[inline]
    pub fn filter(&mut self, frame: [f64; 2]) -> [f64; 2] {
        self.history.filter(frame, self.coefficients)
    }
    #[inline]
    pub fn filter_flushed(&mut self, frame: [f64; 2]) -> [f64; 2] {
        self.history.shaped(frame, self.coefficients, |x| {
            let out = if x.abs() < 1.18e-37 { 0.0 } else { x };
            (out, out)
        })
    }
}

#[derive(Clone, Debug, Default)]
pub struct Average([f64; 2]);

impl Average {
    pub fn push(&mut self, frame: [f64; 2]) -> [f64; 2] {
        let previous = std::mem::replace(&mut self.0, frame);
        std::array::from_fn(|i| (frame[i] + previous[i]) * 0.5)
    }
}

#[derive(Debug, Default)]
pub struct Difference {
    previous: f64,
    feedback: f64,
    silence: crate::stages::SilentFrames,
}

/// The Console5 servo is absent from both C5Raw processors.
#[derive(Debug, Default)]
struct ServoChannel {
    delta: Difference,
    correction: f64,
}

const CORRECTION_GAIN: f64 = 5e-7;

/// The calibrated channel runs this feedback loop at 44.1 kHz. One
/// servo update can counter at most the full centering step of the
/// stored sample, even under sustained overload.
#[derive(Debug, Default)]
pub struct Servo([ServoChannel; 2]);

impl Difference {
    #[inline]
    fn integrate(&mut self, input: f64, transfer: fn(f64) -> f64) -> f64 {
        let delta = self.previous - input;
        self.previous = input;
        self.feedback + transfer(delta)
    }

    #[inline]
    pub fn raw(&mut self, input: f64, centering: f64, transfer: fn(f64) -> f64) -> f64 {
        let output = self.integrate(input, transfer);
        self.feedback = (output * centering).clamp(-1.0, 1.0);
        self.release(input.abs() < 1. / 32768., -input);
        output
    }

    // With centering off, asymmetric slope shaping can leave a constant
    // offset. Preserve live DC and the ordinary tail on each channel.
    #[inline]
    fn release(&mut self, quiet: bool, direct: f64) -> bool {
        if self.silence.advance_while(quiet) == 0 {
            return false;
        }
        // Both raw processors invert the input. Drain only the excess
        // over that low-level signal, even below the dither guard.
        let decay = (self.feedback - direct) * crate::stages::Hold::ORIGINAL.retention();
        self.feedback = crate::noise::flush_tiny(direct + decay);
        true
    }
}

impl Servo {
    const LIMIT: f64 = 0.005 / CORRECTION_GAIN;

    #[inline]
    pub fn process(&mut self, input: [f64; 2], transfer: fn(f64) -> f64) -> [f64; 2] {
        let channels = &mut self.0;
        let output = std::array::from_fn(|ch| channels[ch].delta.integrate(input[ch], transfer));
        for ch in 0..2 {
            channels[ch].correct(input[ch], output[ch]);
        }
        // Test the driven inputs, including the fader ramp. Upstream guard
        // noise and float dither can remain after the source stops.
        let quiet = input.map(|x| x.abs() < f64::from(f32::EPSILON));
        if quiet == [false, false] {
            for channel in channels {
                channel.delta.silence = Default::default();
            }
        } else {
            for ch in 0..2 {
                channels[ch].release(quiet[ch]);
            }
        }
        output
    }
}

impl ServoChannel {
    #[inline]
    fn correct(&mut self, input: f64, output: f64) {
        let next = self.correction + (input - output);
        // Ignore a step the servo cannot follow. In particular a single
        // extreme sample must not pin the correction when normal levels return.
        if next.abs() <= Servo::LIMIT {
            self.correction = next;
        }
        self.delta.feedback = output.clamp(-1.0, 1.0);
        let near_zero = (self.delta.feedback.abs() - 1.0).abs().powf(2.0);
        // The original performs both comparisons even when the first
        // subtraction changes the sign of the correction.
        if self.correction > 0.0 {
            self.correction -= 1e-7;
        }
        if self.correction < 0.0 {
            self.correction += 1e-7;
        }
        self.delta.feedback += self.correction * CORRECTION_GAIN;
        self.delta.feedback *= 1.0 - near_zero * 0.005;
    }

    #[inline]
    fn release(&mut self, quiet: bool) {
        // Decay both memories after the ordinary tail, keeping the audio.
        if self.delta.release(quiet, 0.) {
            let retain = crate::stages::Hold::ORIGINAL.retention();
            self.correction = crate::noise::flush_tiny(self.correction * retain);
        }
    }
}

#[derive(Debug, Default)]
pub struct Drive {
    previous: crate::delay::Interval,
}

impl Drive {
    pub fn blend(&mut self, dry: f64, intensity: f64) -> f64 {
        self.blend_at(dry, intensity, crate::delay::FractionalTap::default())
    }
    #[inline]
    pub fn blend_at(&mut self, dry: f64, intensity: f64, tap: crate::delay::FractionalTap) -> f64 {
        let shaped = dry.sin();
        let prior = self.previous.delay(shaped, tap);
        let weight = (prior + shaped).abs() / 2. * intensity;
        dry * (1.0 - weight) + shaped * weight
    }
}

#[derive(Debug, Default)]
pub struct Cascade {
    filters: [Lowpass; 5],
    chase: Chase<64>,
}

impl Cascade {
    pub fn tune(&mut self, rate: f64, control: f32, resonance: [f64; 5]) {
        self.chase
            .set_fader(1.0 - (1.0 - f64::from(control)).powf(2.0));
        for (filter, q) in self.filters.iter_mut().zip(resonance) {
            filter.tune(20000.0 / rate, q);
        }
    }

    pub fn process(&mut self, mut frame: [f64; 2]) -> [f64; 2] {
        let gain = self.chase.advance();
        let drive = gain + gain * 0.62;
        for filter in &mut self.filters {
            frame = filter
                .filter(frame)
                .map(|x| curve::seven_channel(x * drive));
        }
        if drive > 1.0 {
            frame.map(|x| x / drive)
        } else {
            frame
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Chase, channel::Atmosphere};

    #[test]
    fn atmosphere_compares_against_dry_history_in_order() {
        let mut history = Atmosphere::default();
        let mut limits = [10.0; 13];
        limits[0] = 0.5;
        limits[1] = 0.75;
        assert_eq!(history.constrain(2.0, 1.0, &limits), 0.5);
        // The newest dry sample pulls the signal up to 1.5 before
        // the older zero-valued sample brings it back to 0.75.
        assert_eq!(history.constrain(0.0, 0.0, &limits), 0.75);
    }

    #[test]
    fn console7_short_blocks_keep_a_minimum_fader_ramp() {
        let mut fader = Chase::<64>::default();
        fader.set_fader(0.0);
        assert_eq!(fader.advance(), 0.0);
        fader.set_fader(1.0);
        assert_eq!(fader.advance(), 1.0 / 65.0);
    }
}

#[test]
fn a_console5_overload_cannot_charge_the_servo_indefinitely() {
    // The outer Fader exercises this same design-rate state at
    // 44.1 and 192 kHz in console5_releases_the_offset_after_an_overload.
    for input in [4., f64::from(f32::MAX), f64::MAX] {
        let mut servo = Servo::default();
        for _ in 0..32768 {
            let sample = servo.process([input, -input], curve::arcsine)[0];
            assert!(sample.is_finite() && servo.0[0].correction.abs() <= Servo::LIMIT);
        }
        for _ in 0..65536 {
            servo.process([0., 0.], curve::arcsine);
        }
        let channel = &servo.0[0];
        assert!(channel.delta.feedback.abs() < 1e-7);
        assert!(channel.correction.abs() < 1e-5);
    }
}

#[test]
fn only_the_quiet_servo_releases_after_the_hold() {
    let mut pair = Servo::default();
    let mut reference = Servo::default();
    for frame in 0..32768 {
        let tone = if frame % 4 < 2 { 0.4 } else { -0.3 };
        let input = if frame < 8192 { 4. } else { 0. };
        let output = pair.process([input, tone], curve::arcsine);
        let other = reference.process([tone, tone], curve::arcsine);
        assert_eq!(output[1], other[1]);
        if frame == 8192 + crate::stages::HISTORY_FRAMES - 1 {
            assert!(pair.0[0].correction.abs() > 1.);
        }
    }
    assert!(pair.0[0].correction.abs() < 1e-5);
    assert!(pair.0[0].delta.feedback.abs() < 1e-7);
}
