//! Hermepass and Elliptical share an alternating input filter followed
//! by six weighted poles. Even inaudible poles keep tracking the input.
pub(crate) struct Settings {
    cutoff: [f64; 6],
    weights: [f64; 6],
}

impl Settings {
    pub(crate) fn new(rate: f64, [frequency, slope]: [f32; 2]) -> Self {
        let scale = 0.1 / crate::math::scale(rate);
        let mut frequency = f64::from(frequency).powf(3.0);
        let cutoff = std::array::from_fn(|_| {
            const RATIO: f64 = 0.6180339887498949;
            let value = frequency * scale;
            frequency = frequency * RATIO + 1e-5 * (1.0 - RATIO);
            value
        });
        Self {
            cutoff,
            weights: crate::math::stage_mix(f64::from(slope).powf(3.0)),
        }
    }
}

#[derive(Default)]
pub(crate) struct Highpass {
    first: [f64; 2],
    bank: usize,
    stages: [f64; 6],
}

impl Highpass {
    pub(crate) fn process(&mut self, input: f64, settings: &Settings) -> f64 {
        let first = &mut self.first[self.bank];
        let cutoff = settings.cutoff[0];
        *first = *first * (1.0 - cutoff) + input * cutoff;
        self.bank ^= 1;
        let mut remainder = input - *first;
        let mut correction = *first;
        for ((stage, amount), weight) in self
            .stages
            .iter_mut()
            .zip(settings.cutoff)
            .zip(settings.weights)
        {
            *stage = *stage * (1.0 - amount) + remainder * amount;
            remainder -= *stage;
            if weight > 0.0 {
                correction += *stage * weight;
            }
        }
        input - correction
    }
}
