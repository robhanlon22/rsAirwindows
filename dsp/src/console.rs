//! Shared console stages. Transfer curves stay independent of the host,
//! so a processor can put a fader or an ultrasonic filter on either side.
pub(crate) mod channel;
pub(crate) mod curve;
pub(crate) mod desk;
pub(crate) mod purest;
pub(crate) mod r;
pub(crate) mod strip;
pub(crate) mod x3;

/// The clean and oversampled driver share Mackity's input law and curve.
pub(crate) fn mackity_gain(drive: f64) -> f64 {
    let gain = drive * 10.0;
    gain * gain
}

pub(crate) fn mackity_saturate(sample: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0);
    x - x.powf(5.0) * 0.1768
}

/// Snap each interpolation cycle to a whole number of samples. The
/// control and detector clocks share this rule but advance independently.
#[derive(Clone, Copy)]
pub(crate) struct Timing {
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

    fn compressor(scale: f64, attack: f64, release: f64) -> (Self, f64) {
        let rate = 2.0 / scale.powf(0.5 - (scale - 1.0) * 0.0375);
        let speed = |x: f64, floor: f64| (((1.0 - x) * 0.4).powf(4.0) / scale).max(floor) / rate;
        (Self::new(speed(attack, 0.0001)), speed(release, 1e-5))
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
/// controls keep moving. Console7 uses a shorter, block-limited ramp.
#[derive(Debug)]
pub(crate) struct Chase<const MINIMUM: u16 = 350> {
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
        }
    }
}

impl Chase {
    pub(crate) fn set(&mut self, target: f64) {
        self.retarget(target, self.target != target, 2500.0);
    }
}

impl Chase<64> {
    pub(crate) fn set_fader(&mut self, target: f64, frames: usize) {
        self.retarget(target, self.current != target, frames as f64);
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

    pub(crate) fn advance(&mut self) -> f64 {
        self.speed = (self.speed * 0.9999 - 0.01).max(f64::from(MINIMUM));
        self.current = (self.current * self.speed + self.target) / (self.speed + 1.0);
        self.current
    }
}

/// Direct form I, retaining the exact input and output delays through
/// coefficient changes. Transposed form II has different rounding.
#[derive(Debug, Default)]
pub(crate) struct Lowpass {
    coefficients: [f64; 5],
    history: [[f64; 4]; 2],
}

impl Lowpass {
    pub(crate) fn tune(&mut self, cutoff: f64, resonance: f64) {
        let k = (std::f64::consts::PI * cutoff).tan();
        let norm = 1.0 / (1.0 + k / resonance + k * k);
        let a0 = k * k * norm;
        self.coefficients = [
            a0,
            2.0 * a0,
            a0,
            2.0 * (k * k - 1.0) * norm,
            (1.0 - k / resonance + k * k) * norm,
        ];
    }

    pub(crate) fn filter(&mut self, frame: [f64; 2]) -> [f64; 2] {
        self.process(frame, false)
    }

    pub(crate) fn filter_flushed(&mut self, frame: [f64; 2]) -> [f64; 2] {
        self.process(frame, true)
    }

    fn process(&mut self, frame: [f64; 2], flush: bool) -> [f64; 2] {
        let [a0, a1, a2, b1, b2] = self.coefficients;
        std::array::from_fn(|i| {
            let [x1, x2, y1, y2] = self.history[i];
            let x = frame[i];
            let y = a0 * x + a1 * x1 + a2 * x2 - b1 * y1 - b2 * y2;
            let y = if flush && y.abs() < 1.18e-37 { 0.0 } else { y };
            self.history[i] = [x, x1, y, y1];
            y
        })
    }
}

#[derive(Debug, Default)]
pub(crate) struct Average([f64; 2]);

impl Average {
    pub(crate) fn push(&mut self, frame: [f64; 2]) -> [f64; 2] {
        let previous = std::mem::replace(&mut self.0, frame);
        std::array::from_fn(|i| (frame[i] + previous[i]) * 0.5)
    }
}

#[derive(Debug, Default)]
pub(crate) struct Difference {
    previous: f64,
    feedback: f64,
    correction: f64,
}

pub(crate) struct Servo {
    trim: f64,
    bass: f64,
}

impl Servo {
    pub(crate) fn new(rate: f64) -> Self {
        let scale = crate::math::scale(rate);
        Self {
            trim: 1e-7 / scale,
            bass: 0.005 / scale,
        }
    }
}

impl Difference {
    fn integrate(&mut self, input: f64, transfer: fn(f64) -> f64) -> f64 {
        let delta = self.previous - input;
        self.previous = input;
        self.feedback + transfer(delta)
    }

    pub(crate) fn raw(&mut self, input: f64, centering: f64, transfer: fn(f64) -> f64) -> f64 {
        let output = self.integrate(input, transfer);
        self.feedback = (output * centering).clamp(-1.0, 1.0);
        output
    }

    pub(crate) fn corrected(&mut self, input: f64, servo: &Servo, transfer: fn(f64) -> f64) -> f64 {
        let output = self.integrate(input, transfer);
        self.correction += input - output;
        self.feedback = output.clamp(-1.0, 1.0);
        let near_zero = (self.feedback.abs() - 1.0).abs().powf(2.0);
        // The original performs both comparisons even when the first
        // subtraction changes the sign of the correction.
        if self.correction > 0.0 {
            self.correction -= servo.trim;
        }
        if self.correction < 0.0 {
            self.correction += servo.trim;
        }
        self.feedback += self.correction * 5e-7;
        self.feedback *= 1.0 - near_zero * servo.bass;
        output
    }
}

#[derive(Debug, Default)]
pub(crate) struct Drive {
    previous: f64,
}

impl Drive {
    pub(crate) fn blend(&mut self, dry: f64, intensity: f64) -> f64 {
        let shaped = dry.sin();
        let weight = (self.previous + shaped).abs() / 2.0 * intensity;
        self.previous = shaped;
        dry * (1.0 - weight) + shaped * weight
    }
}

#[derive(Default)]
pub(crate) struct Cascade {
    filters: [Lowpass; 5],
    chase: Chase<64>,
}

impl Cascade {
    pub(crate) fn tune(&mut self, rate: f64, frames: usize, control: f32, resonance: [f64; 5]) {
        self.chase
            .set_fader(1.0 - (1.0 - f64::from(control)).powf(2.0), frames);
        for (filter, q) in self.filters.iter_mut().zip(resonance) {
            filter.tune(20000.0 / rate, q);
        }
    }

    pub(crate) fn process(&mut self, mut frame: [f64; 2]) -> [f64; 2] {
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
    use super::{channel::Atmosphere, Chase};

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
        fader.set_fader(0.0, 8);
        assert_eq!(fader.advance(), 0.0);
        fader.set_fader(1.0, 8);
        assert_eq!(fader.advance(), 1.0 / 65.0);
    }
}
