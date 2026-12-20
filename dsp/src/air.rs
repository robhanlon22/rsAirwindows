//! Predict the ground component from four previous samples and
//! successive differences, then independently mix the residual air.
#[derive(Debug)]
pub struct Gains {
    air: f64,
    ground: f64,
    tuning: Tuning,
}

#[derive(Debug)]
pub struct Tuning {
    ceiling: f64,
    balance: f64,
}

impl Tuning {
    pub fn new(scale: f64) -> Self {
        Self {
            ceiling: 0.3 * scale.sqrt(),
            balance: 0.457 - 0.017 * scale,
        }
    }
}

impl Gains {
    pub fn new(air: f32, ground: f32, scale: f64) -> Self {
        let mut air = f64::from(air) * 2.0;
        if air > 1.0 {
            air = air.powf(3.0 + scale.sqrt());
        }
        Self {
            air,
            ground: f64::from(ground) * 2.0,
            tuning: Tuning::new(scale),
        }
    }
}

#[derive(Debug, Default)]
pub struct Predictor {
    history: [f64; 4],
    gain: f64,
    ground: f64,
}

/// Recombine the predicted bands after their individual gains. The
/// predictor resonates near a quarter of the sample rate at 192 kHz.
/// Preserve the dry level, even when it already exceeds the normal knee.
#[inline]
pub fn mix(input: f64, ground: f64, air_gain: f64, lower_bands: f64) -> f64 {
    let output = (input - ground) * air_gain + lower_bands;
    crate::clip::soft_limit(output, input.abs().max(8.0))
}

impl Predictor {
    pub fn process(&mut self, x: f64, gains: &Gains) -> f64 {
        let ground = self.ground(x, &gains.tuning);
        mix(x, ground, gains.air, ground * gains.ground)
    }

    /// ConsoleX and Stonefire split the averaged ground into two more
    /// bands before mixing it with the residual air.
    pub fn ground(&mut self, x: f64, tuning: &Tuning) -> f64 {
        let [a, b, c, d] = self.history;
        let deltas = [a - x, b - a, c - b, d - c];
        let [first, second, third] = std::array::from_fn(|i| deltas[i + 1] - deltas[i]);
        let recent = second - first;
        let prior = third - second;
        let predicted = -(a + deltas[2] + prior - (prior + recent) * 0.5);
        self.gain = (self.gain * 0.5 + (x - predicted).abs() * 0.5).min(tuning.ceiling);
        self.history = [self.gain * predicted + x, a, b, c];
        let next = x - (predicted * 0.5 + x * tuning.balance);
        let ground = (next + self.ground) * 0.5;
        self.ground = next;
        ground
    }
}

/// The immediate signal is the air branch before subtracting the
/// predicted ground. Air4's slew mix reduces its unmodified share.
#[derive(Debug, Default)]
pub struct Foreground;
impl<const N: usize> crate::resample::Direct<N> for Foreground {
    fn direct(input: [f64; 2], params: &[f32; N]) -> [f64; 2] {
        const {
            assert!(N == 2 || N == 4);
        }
        let dry = if N == 4 {
            1. - f64::from(params[3])
        } else {
            1.
        };
        let gain = Gains::new(params[0], params[1], 1.).air * dry;
        input.map(|x| x * gain)
    }

    fn finish(output: [f64; 2]) -> [f64; 2] {
        // Combining the full-band input and the reconstructed correction
        // can overshoot the soft limiter's +/-16 asymptotes.
        output.map(|x| x.clamp(-16., 16.))
    }
}

/// Alternating resonator. Its phase selects which lower-frequency bank
/// runs, before the high update in Air and after it in Air2.
#[derive(Debug, Default)]
pub struct Pair {
    previous: f64,
    even: f64,
    odd: f64,
    add_even: bool,
}

impl Pair {
    /// Release the stored audio without changing odd/even selection.
    pub fn decay(&mut self, gain: f64) {
        self.previous = crate::noise::flush_tiny(self.previous * gain);
        self.even = crate::noise::flush_tiny(self.even * gain);
        self.odd = crate::noise::flush_tiny(self.odd * gain);
    }

    pub fn bank(&self) -> usize {
        usize::from(self.add_even)
    }

    #[inline]
    pub fn process(&mut self, x: f64, level: f64, damping: f64) -> f64 {
        let delta = self.previous - x;
        self.previous = x;
        let correction = if self.add_even {
            self.even += delta;
            self.odd -= delta;
            self.even * level
        } else {
            self.odd += delta;
            self.even -= delta;
            self.odd * level
        };
        self.odd = (self.odd - (self.odd - self.even) / 256.0) / damping;
        self.even = (self.even - (self.even - self.odd) / 256.0) / damping;
        self.add_even = !self.add_even;
        correction
    }
}

/// Three phases transfer the two-sample difference between adjacent cells.
#[derive(Debug, Default)]
pub struct Triplet {
    cells: [f64; 3],
    history: [f64; 2],
    phase: usize,
}
impl Triplet {
    /// The previous two inputs and the accumulated corrections all
    /// belong to the suspended band. Keep the next phase selection.
    pub fn decay(&mut self, gain: f64) {
        for value in self.cells.iter_mut().chain(&mut self.history) {
            *value = crate::noise::flush_tiny(*value * gain);
        }
    }

    #[inline]
    pub fn process(&mut self, x: f64, level: f64, damping: f64) -> f64 {
        let delta = self.history[1] - x;
        self.history = [x, self.history[0]];
        self.cells[self.phase] += delta;
        self.cells[(self.phase + 2) % 3] -= delta;
        let correction = self.cells[self.phase] * level;
        self.cells = self.cells.map(|v| v / damping);
        self.phase = (self.phase + 1) % 3;
        correction
    }
}

/// Match the predictor's four feedback ages without decimating the input.
/// At 192 kHz the fourth age plus interpolation support fits in 21 frames.
#[derive(Debug, Default)]
pub struct Timed {
    states: [[f64; 3]; 32],
    pos: usize,
}
// Seven causal taps match DC and the three grid pairs used by the
// fractional windows (5.12, 10.24 and 15.36 kHz). Near 48 kHz the
// shortest lag must be interpolated right at the causal edge.
#[derive(Debug, Default)]
struct Phase {
    start: usize,
    weights: [f64; 7],
}
impl Phase {
    fn new(scale: f64, age: f64) -> Self {
        let start = (age as usize).saturating_sub(3);
        let phase = age - start as f64;
        let omega = std::f64::consts::PI * (5120. / 44100.) / scale;
        let weights = std::array::from_fn(|i| {
            (0..7)
                .filter(|j| i != *j)
                .map(|j| ((phase - j as f64) * omega).sin() / ((i as f64 - j as f64) * omega).sin())
                .product()
        });
        Self { start, weights }
    }
}
#[derive(Debug, Default)]
pub struct Timing {
    rate: f64,
    lags: [Phase; 4],
}
impl Timing {
    pub fn prepare(&mut self, rate: f64) {
        if self.rate != rate {
            let scale = crate::math::scale(rate);
            self.lags = std::array::from_fn(|i| Phase::new(scale, (i + 1) as f64 * scale - 1.));
            self.rate = rate;
        }
    }
}
impl Timed {
    #[inline]
    pub fn process(&mut self, x: f64, gains: &Gains, timing: &Timing) -> f64 {
        let ground = self.ground(x, &gains.tuning, timing);
        mix(x, ground, gains.air, ground * gains.ground)
    }

    #[inline]
    pub fn ground(&mut self, x: f64, tuning: &Tuning, timing: &Timing) -> f64 {
        let taps = |i: usize, ch: usize| {
            timing.lags[i]
                .weights
                .iter()
                .enumerate()
                .map(|(j, w)| w * self.states[(j + timing.lags[i].start + self.pos) & 31][ch])
                .sum::<f64>()
        };
        let mut predictor = Predictor {
            history: std::array::from_fn(|i| taps(i, 0)),
            gain: taps(0, 1).clamp(0., tuning.ceiling),
            ground: taps(0, 2),
        };
        let out = predictor.ground(x, tuning);
        self.pos = self.pos.wrapping_sub(1) & 31;
        self.states[self.pos] = [predictor.history[0], predictor.gain, predictor.ground];
        out
    }
}

/// The adaptive Kalman crossover couples its velocity, acceleration and
/// gain history. Convert just the low band and align the native input.
#[derive(Debug, Default)]
pub struct Crossover {
    bass: [crate::filters::kalman::Predictor; 2],
    clock: crate::resample::Parallel<f64>,
}

impl Crossover {
    pub fn prepare(&mut self, rate: f64) {
        self.clock.start_at_zero(rate);
    }
    #[inline]
    pub fn split(&mut self, source: [f64; 2], range: f64) -> ([f64; 2], [f64; 2]) {
        if let Some((input, control)) = self.clock.capture(source, source, range) {
            self.clock.push(std::array::from_fn(|ch| {
                self.bass[ch].process(input[ch], control) * 0.777
            }));
        }
        self.clock.frame()
    }
}
