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

/// Pear and Pear2 use the same two-millisecond control ramps and
/// crossfade complete cascade outputs. Continue running the outgoing
/// poles until their last audible frame, even on a mid-fade reversal.
#[derive(Debug, Default)]
pub struct Cascade<const N: usize> {
    depth: crate::stages::StereoDepth<N>,
    taps: crate::stages::Selection<N>,
    controls: crate::ramp::Controls<3>,
}

impl<const N: usize> Cascade<N> {
    pub fn process(
        &mut self,
        bank: &mut [[Pole; 2]; N],
        raw: [f64; 2],
        input: [f64; 2],
        settings: [f64; 3],
        count: usize,
        rate: f64,
    ) -> [f64; 2] {
        let [frequency, nonlinear, mix] = self.controls.follow(settings, rate);
        let end = self.taps.advance(count, rate);
        let stages = self
            .depth
            .active(bank, end, [&[raw[0]], &[raw[1]]], Pole::attenuate);
        let mut frame = input;
        let mut filtered = input.map(|x| x * self.taps.weight(0));
        for (i, stage) in stages.iter_mut().enumerate() {
            let gain = self.taps.weight(i + 1);
            for ch in 0..2 {
                let x = frame[ch];
                let cutoff = (frequency * (1. + x * nonlinear)).abs().min(1.);
                frame[ch] = Tuning::new(cutoff, rate).apply(&mut stage[ch], x);
                filtered[ch] += frame[ch] * gain;
            }
        }
        let wet = 2. * mix - 1.;
        let dry = (2. - 2. * mix).min(1.);
        std::array::from_fn(|i| filtered[i] * wet + input[i] * dry)
    }
}

/// Retune both memories using the same bilinear substitution as the
/// angle filter. Frequency is specified on the design clock.
#[derive(Debug, Clone, Copy)]
pub struct Tuning {
    pub frequency: f64,
    warp: f64,
    position: [f64; 3],
    slope: [f64; 3],
}

impl Tuning {
    #[inline]
    pub fn new(frequency: f64, rate: f64) -> Self {
        Self::at(frequency, rate, 44100.)
    }

    #[inline]
    pub fn at(frequency: f64, rate: f64, reference: f64) -> Self {
        let warp = (reference - rate) / (reference + rate);
        let f = frequency;
        let h = f * 0.5;
        let r = 1. - f;
        let a = warp * r;
        let b = warp * h;
        // Solve the two coupled updates for each basis vector once
        // per tuning. A cascade reuses these rows for up to 90 poles.
        let inverse = ((1. - a) * (1. - b) + a * b).recip();
        let row = |x: f64, y: f64| {
            [
                (x * f + y * h) * inverse,
                (x * r - y * h) * inverse,
                (x * r + y * h) * inverse,
            ]
        };
        Self {
            frequency,
            warp,
            position: row(1. - b, a),
            slope: row(-b, 1. - a),
        }
    }

    #[inline]
    pub fn apply(self, pole: &mut Pole, input: f64) -> f64 {
        let f = self.frequency;
        let q = self.warp;
        if q == 0. {
            return pole.process(input, f);
        }
        let (u, v) = (pole.previous, pole.slew);
        let dot = |[x, a, b]: [f64; 3]| x * input + (a * u + b * v);
        let y = dot(self.position);
        let s = dot(self.slope);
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
#[inline]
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
    fn prepared_rows_match_the_two_delayed_memories() {
        for rate in [44_100., 48_000., 96_000., 192_000.] {
            let q = (44100. - rate) / (44100. + rate);
            for f in [0., 0.0001, 0.37, 0.875, 1.] {
                let mut pole = Pole {
                    previous: -0.25,
                    slew: 0.5,
                };
                let x = 0.375;
                let y = Tuning::new(f, rate).apply(&mut pole, x);
                // Reconstruct both delayed states from the measured
                // result, then check the original simultaneous equations.
                let s = (pole.slew + q * 0.5) / (1. - q * q);
                let position = q * y - 0.25;
                let velocity = q * s + 0.5;
                assert!((y - (f * x + (1. - f) * (position + velocity))).abs() < 1e-14);
                assert!((s - (x - position + velocity) * f * 0.5).abs() < 1e-14);
                assert!((pole.previous - (y - q * position)).abs() < 1e-14);
            }
        }
    }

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
