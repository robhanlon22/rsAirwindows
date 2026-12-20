//! Shared filter responses, coefficient ramps and signal paths for the
//! X, Y, Z, Region, crossover and tone control families.
//!
//! Fast retuning can alternately reinforce the two feedback terms even
//! when either setting alone is stable. Sections feeding an existing
//! saturator allow 4096 times full scale in the feedback pair so normal
//! resonant peaks, including the 96 kHz reference renders, pass unchanged.
//! Other paths choose their bounds locally, before the next gain stage.
use crate::{biquad::TransposedState, ramp::Ramp};

/// A bilinear bandpass peaks at the requested frequency but the sides
/// of that peak move with the sample rate. The log-frequency slope of
/// tan(pi*f) is 2*pi*f/sin(2*pi*f). Match the bandwidth at the peak
/// to the original 44.1 kHz filter. Both frequencies are below Nyquist.
pub fn matched_q(hz: f64, rate: f64, q: f64) -> f64 {
    if rate == 44_100. || hz == 0. {
        return q;
    }
    let sinc = |x: f64| x.sin() / x;
    let angle = std::f64::consts::TAU * hz;
    q * (sinc(angle / rate) / sinc(angle / 44_100.))
}

pub mod angle;
pub mod baxandall;
pub mod classic;
pub mod crossover;
pub mod crush;
mod direct;
pub mod drive;
mod feedback;
pub use feedback::Feedback;
pub mod holt;
pub(crate) mod integrator;
pub use integrator::Resonator;
pub mod kalman;
pub mod limits;
pub mod menu;
pub mod parametric;
pub(crate) mod power;
pub mod regions;
mod retune;
pub mod sections;
pub mod srsly;
pub mod svf;
pub mod y;
pub mod z;

#[expect(
    clippy::approx_constant,
    reason = "Preserve the rounded Q used by the original X and Region bands"
)]
const REGION_Q: f64 = 0.7071;

pub trait Response: Default + Send {
    fn numerator(k: f64, norm: f64, resonance: f64) -> [f64; 3];
}

#[derive(Debug, Default)]
pub struct Lowpass;
#[derive(Debug, Default)]
pub struct Highpass;
#[derive(Debug, Default)]
pub struct Bandpass;
#[derive(Debug, Default)]
pub struct Notch;

impl Response for Lowpass {
    fn numerator(k: f64, norm: f64, _: f64) -> [f64; 3] {
        let gain = k * k * norm;
        [gain, 2.0 * gain, gain]
    }
}

impl Response for Highpass {
    fn numerator(_: f64, norm: f64, _: f64) -> [f64; 3] {
        [norm, -2.0 * norm, norm]
    }
}

impl Response for Bandpass {
    fn numerator(k: f64, norm: f64, resonance: f64) -> [f64; 3] {
        let gain = k / resonance * norm;
        [gain, 0.0, -gain]
    }
}

impl Response for Notch {
    fn numerator(k: f64, norm: f64, _: f64) -> [f64; 3] {
        let gain = (1.0 + k * k) * norm;
        [gain, 2.0 * (k * k - 1.0) * norm, gain]
    }
}

#[derive(Debug, Default, Clone, Copy)]
#[must_use]
pub struct Coefficients {
    pub feedforward: [f64; 3],
    pub feedback: [f64; 2],
}

/// Use the slower pole when the roots are real, as in ZBandpass.
/// A complex conjugate pair has a common radius of sqrt(b2).
fn pole_radius([b1, b2]: [f64; 2]) -> f64 {
    let discriminant = b1 * b1 - 4.0 * b2;
    if discriminant > 0.0 {
        0.5 * (b1.abs() + discriminant.sqrt())
    } else {
        b2.sqrt()
    }
}

impl Coefficients {
    fn pole_radius(self) -> f64 {
        pole_radius(self.feedback)
    }

    pub fn tune<R: Response>(frequency: f64, resonance: f64) -> Self {
        Self::from_warped::<R>((std::f64::consts::PI * frequency).tan(), resonance)
    }

    pub(crate) fn from_warped<R: Response>(k: f64, resonance: f64) -> Self {
        let norm = 1.0 / (1.0 + k / resonance + k * k);
        Self {
            feedforward: R::numerator(k, norm, resonance),
            feedback: [
                2.0 * (k * k - 1.0) * norm,
                (1.0 - k / resonance + k * k) * norm,
            ],
        }
    }

    /// Drive just the antisymmetric band-pass numerator. The poles stay fixed.
    #[inline]
    fn driven_bandpass(self, input: f64, drive: f64) -> Self {
        let feed = (self.feedforward[0] * (1.0 + input * drive)).abs().min(1.0);
        Self {
            feedforward: [feed, 0.0, -feed],
            feedback: self.feedback,
        }
    }

    #[inline]
    pub fn interpolate(self, target: Self, ramp: Ramp) -> Self {
        Self {
            feedforward: std::array::from_fn(|i| {
                ramp.between(self.feedforward[i], target.feedforward[i])
            }),
            feedback: std::array::from_fn(|i| ramp.between(self.feedback[i], target.feedback[i])),
        }
    }
}

/// Endpoints of a host-block coefficient ramp, independent of the signal history.
#[derive(Debug, Default, Clone, Copy)]
pub struct CoefficientRamp {
    start: Coefficients,
    end: Coefficients,
    initialized: bool,
}

impl CoefficientRamp {
    /// Start at the requested response. Subsequent blocks ramp from
    /// the previous target, even if its first gain happened to be zero.
    pub fn retune(&mut self, target: Coefficients) {
        self.start = if self.initialized { self.end } else { target };
        self.end = target;
        self.initialized = true;
    }

    #[inline]
    pub fn at(&self, ramp: Ramp) -> Coefficients {
        self.start.interpolate(self.end, ramp)
    }
}

#[derive(Debug, Default, Clone)]
struct Section {
    history: [TransposedState; 2],
}

impl Section {
    #[inline]
    fn filter(&mut self, input: [f64; 2], coefficients: Coefficients) -> [f64; 2] {
        std::array::from_fn(|i| self.history[i].filter(input[i], coefficients))
    }

    fn bound<const LIMIT: u16>(&mut self) {
        for channel in &mut self.history {
            channel.bound::<LIMIT>();
        }
    }
}

/// Keep the last poles with the samples they produced. When a cascade
/// bypasses a stage, both can be suspended or cleared together.
#[derive(Debug, Default, Clone)]
struct MovingSection {
    feedback: Feedback,
    state: Section,
}

impl MovingSection {
    #[inline]
    fn retune(&mut self, coefficients: Coefficients) {
        self.feedback.retune(coefficients, &mut self.state.history);
    }
}

/// Y and Z2 bracket a nonlinear path with the same lowpass. The poles
/// change only at a new clock, but the two stereo histories stay independent.
#[derive(Debug, Default)]
struct UltrasonicPair {
    design: [f64; 2],
    coefficients: Coefficients,
    pre: Section,
    post: Section,
}

impl UltrasonicPair {
    fn tune(&mut self, frequency: f64, resonance: f64) {
        let design = [frequency, resonance];
        if self.design == design {
            return;
        }
        let next = Coefficients::tune::<Lowpass>(frequency, resonance);
        for section in [&mut self.pre, &mut self.post] {
            Feedback::transfer(
                self.coefficients.feedback,
                next.feedback,
                &mut section.history,
            );
        }
        self.design = design;
        self.coefficients = next;
    }

    #[inline]
    fn before(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.pre.filter(input, self.coefficients)
    }

    #[inline]
    fn after(&mut self, input: [f64; 2]) -> [f64; 2] {
        self.post.filter(input, self.coefficients)
    }
}
