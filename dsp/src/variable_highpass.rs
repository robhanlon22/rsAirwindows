//! Hermepass and Elliptical share an alternating input filter followed
//! by six weighted poles. Even inaudible poles keep tracking the input.
#[derive(Debug)]
pub struct Settings {
    cutoff: [crate::math::Lowpass; 6],
    weights: [f64; 6],
}

impl Settings {
    pub fn new(rate: f64, [frequency, slope]: [f32; 2]) -> Self {
        let mut frequency = f64::from(frequency).powf(3.0);
        // At zero the whole chain is disabled. The small offset on
        // the later active stages must not keep an old DC level alive.
        let cutoff = if frequency == 0.0 {
            [0.0; 6]
        } else {
            std::array::from_fn(|_| {
                const RATIO: f64 = 0.6180339887498949;
                let value = frequency * 0.1;
                frequency = frequency * RATIO + 1e-5 * (1.0 - RATIO);
                value
            })
        };
        Self {
            cutoff: cutoff.map(|amount| crate::math::Lowpass::new(amount, rate)),
            weights: crate::math::stage_mix(f64::from(slope).powf(3.0)),
        }
    }
}

#[derive(Debug, Default)]
pub struct Highpass {
    first: [f64; 2],
    bank: usize,
    stages: [f64; 6],
}

impl Highpass {
    pub fn process(&mut self, input: f64, settings: &Settings) -> f64 {
        let first = &mut self.first[self.bank];
        let cutoff = settings.cutoff[0];
        let first = cutoff.process(first, input);
        self.bank ^= 1;
        let mut remainder = input - first;
        let mut correction = first;
        for ((stage, amount), weight) in self
            .stages
            .iter_mut()
            .zip(settings.cutoff)
            .zip(settings.weights)
        {
            let filtered = amount.process(stage, remainder);
            remainder -= filtered;
            if weight > 0.0 {
                correction += filtered * weight;
            }
        }
        input - correction
    }
}
