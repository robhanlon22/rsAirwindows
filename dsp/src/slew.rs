//! Slew thresholds are derived from the single-precision control.
//! Sinew converts before subtraction, so it supplies its own limit.
pub(crate) fn threshold(amount: f32, scale: f64) -> f64 {
    f64::from(1.0 - amount).powf(4.0) / scale
}

pub(crate) fn thresholds(amount: f32, rate: f64) -> [f64; 10] {
    let mut limit = threshold(amount, crate::math::scale(rate));
    let mut stages = [0.0; 10];
    for stage in stages.iter_mut().rev() {
        *stage = limit;
        limit *= 1.618033988749895;
    }
    stages
}

pub(crate) fn limit(input: f64, previous: f64, change: f64, threshold: f64) -> f64 {
    if change > threshold {
        previous + threshold
    } else if -change > threshold {
        previous - threshold
    } else {
        input
    }
}

#[derive(Default)]
pub(crate) struct Stage {
    last: [f64; 2],
    memory: [f64; 2],
}

pub(crate) enum Curve {
    Platinum,
    Halo(f64),
}

impl Stage {
    pub(crate) fn predict(&mut self, input: [f64; 2], limit: f64, curve: &Curve) -> [f64; 2] {
        std::array::from_fn(|ch| {
            let last = self.last[ch];
            let distance = last - self.memory[ch];
            let predicted = distance * 0.6180339887498949;
            let mut sample = input[ch];
            let rise = match *curve {
                Curve::Platinum => 0.156,
                Curve::Halo(halo) => halo,
            };
            if sample - last - predicted > limit {
                sample = last - distance * rise + limit * (1.0 - rise);
            }
            // Recheck the updated sample. The falling edge follows a different slope.
            if -(sample - last - predicted) > limit {
                sample = match *curve {
                    Curve::Platinum => last - distance * 0.2 - limit * 0.8,
                    Curve::Halo(halo) => {
                        last - distance * halo * 0.78 - limit * (1.0 - halo * 0.78)
                    }
                };
            }
            self.memory[ch] = last * (1.0 - rise);
            self.last[ch] = sample;
            sample
        })
    }
}

pub(crate) fn sinew(input: f64, previous: f64, threshold: f64, unchanged: f64) -> f64 {
    let amount = threshold * (previous * previous).cos();
    limit(unchanged, previous, input - previous, amount)
}
