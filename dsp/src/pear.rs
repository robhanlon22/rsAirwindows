#[derive(Debug, Default)]
pub struct Pole {
    previous: f64,
    slew: f64,
}

impl Pole {
    pub(crate) fn from_sample(previous: f64) -> Self {
        Self { previous, slew: 0. }
    }

    pub fn attenuate(&mut self, gain: f64) {
        self.previous = crate::noise::flush_tiny(self.previous * gain);
        self.slew = crate::noise::flush_tiny(self.slew * gain);
    }

    pub fn process_nonlinear(&mut self, input: f64, frequency: f64, sensitivity: f64) -> f64 {
        let cutoff = (frequency * (1.0 + input * sensitivity)).abs().min(1.0);
        self.process(input, cutoff)
    }

    pub fn process(&mut self, input: f64, frequency: f64) -> f64 {
        let slew = (input - self.previous + self.slew) * frequency * 0.5;
        self.previous = frequency * input + (1.0 - frequency) * (self.previous + self.slew);
        self.slew = slew;
        self.previous
    }
}

/// Retune both memories using the same bilinear substitution as the
/// angle filter. Frequency remains on the original 44.1 kHz scale.
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    pub frequency: f64,
    warp: f64,
    inverse: f64,
    a: f64,
    b: f64,
}

impl Tuning {
    #[inline]
    pub fn new(frequency: f64, rate: f64) -> Self {
        let warp = (44100. - rate) / (44100. + rate);
        let a = warp * (1. - frequency);
        let b = warp * frequency * 0.5;
        Self {
            frequency,
            warp,
            a,
            b,
            inverse: ((1. - a) * (1. - b) + a * b).recip(),
        }
    }

    #[inline]
    pub fn apply(self, pole: &mut Pole, input: f64) -> f64 {
        let f = self.frequency;
        let q = self.warp;
        if q == 0. {
            return pole.process(input, f);
        }
        // Each delayed state is q times the current output plus its
        // stored remainder. Solve the two simultaneous equations.
        let u = pole.previous;
        let v = pole.slew;
        let (a, b) = (self.a, self.b);
        let position = f * input + (1. - f) * (u + v);
        let slope = (input - u + v) * f * 0.5;
        let y = ((1. - b) * position + a * slope) * self.inverse;
        let s = ((1. - a) * slope - b * position) * self.inverse;
        pole.previous = y - q * (q * y + u);
        pole.slew = s - q * (q * s + v);
        y
    }
}

pub fn frequencies<const N: usize>(rate: f64, offsets: [f64; N]) -> [Tuning; N] {
    offsets.map(|offset| Tuning::new(0.564_f64.powf(1.5 + offset), rate))
}

/// Each pole extracts the low side of a crossover. Recombine from the
/// top down so each pass retains the original summation order.
pub fn equalize<const N: usize>(
    mut input: f64,
    stages: &mut [[Pole; N]],
    frequencies: [Tuning; N],
    gains: [f64; N],
    bass: f64,
) -> f64 {
    for stage in stages {
        let mut low = input;
        let mut sum = 0.0;
        for ((pole, frequency), gain) in stage.iter_mut().zip(frequencies).zip(gains) {
            let previous = low;
            low = frequency.apply(pole, previous);
            sum += (previous - low) * gain;
        }
        input = sum + low * bass;
    }
    input
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warped_poles_stay_stable_at_both_frequency_limits() {
        for rate in [44100., 48000., 88199., 132300., 192000.] {
            let mut pole = Pole::default();
            for i in 0..4096 {
                let f = if i % 3 == 2 { 1. } else { 0.0001 };
                let y = Tuning::new(f, rate).apply(&mut pole, if i % 2 == 0 { 1. } else { -1. });
                assert!(y.abs() < 3.);
            }
            let tuning = Tuning::new(0.25, rate);
            for _ in 0..4096 {
                tuning.apply(&mut pole, 0.);
            }
            assert!(tuning.apply(&mut pole, 0.).abs() < 1e-12);
        }
    }
}
