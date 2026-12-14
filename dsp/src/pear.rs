#[derive(Debug, Default)]
pub(crate) struct Pole {
    previous: f64,
    slew: f64,
}

impl Pole {
    pub(crate) fn process(&mut self, input: f64, frequency: f64) -> f64 {
        let slew = (input - self.previous + self.slew) * frequency * 0.5;
        self.previous = frequency * input + (1.0 - frequency) * (self.previous + self.slew);
        self.slew = slew;
        self.previous
    }
}

pub(crate) fn frequencies<const N: usize>(rate: f64, offsets: [f64; N]) -> [f64; N] {
    let scale = crate::math::scale(rate);
    let factor = scale.sqrt() + scale * 0.5;
    offsets.map(|offset| 0.564_f64.powf(factor + offset))
}

/// Each pole extracts the low side of a crossover. Recombine from the
/// top down so each pass retains the original summation order.
pub(crate) fn equalize<const N: usize>(
    mut input: f64,
    stages: &mut [[Pole; N]],
    frequencies: [f64; N],
    gains: [f64; N],
    bass: f64,
) -> f64 {
    for stage in stages {
        let mut low = input;
        let mut sum = 0.0;
        for ((pole, frequency), gain) in stage.iter_mut().zip(frequencies).zip(gains) {
            let previous = low;
            low = pole.process(previous, frequency);
            sum += (previous - low) * gain;
        }
        input = sum + low * bass;
    }
    input
}
