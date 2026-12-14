//! The guitar models split each stage into successive residual bands.
//! Keep the second position update, which uses the newly filtered sample.
#[derive(Clone, Copy, Default)]
struct Pole {
    position: f64,
    angle: f64,
}

impl Pole {
    fn process(&mut self, input: f64, f: f64) -> f64 {
        self.angle = self.angle * (1.0 - f) + (input - self.position) * f;
        let base = (self.position + self.angle * f) * (1.0 - f);
        let filtered = base + input * f;
        self.position = base + filtered * f;
        filtered
    }
}

pub(crate) struct Stack<const N: usize> {
    poles: Box<[[Pole; N]]>,
}

impl<const N: usize> Default for Stack<N> {
    fn default() -> Self {
        Self {
            poles: vec![[Pole::default(); N]; 40].into_boxed_slice(),
        }
    }
}

impl<const N: usize> Stack<N> {
    pub(crate) fn clear(&mut self) {
        self.poles.fill([Pole::default(); N]);
    }

    pub(crate) fn equalize(
        &mut self,
        i: usize,
        stage: usize,
        mut sample: f64,
        gains: &[f64],
        mut frequency: f64,
        tuning: f64,
    ) -> f64 {
        let mut output = 0.0;
        for (pole, gain) in self.poles[stage * 2 + i].iter_mut().zip(gains) {
            let band = pole.process(sample, frequency);
            output += (sample - band) * gain;
            sample = band;
            frequency *= tuning;
        }
        output + sample * gains[N]
    }
}

pub(crate) fn voicing(params: &[f32; 10]) -> [f64; 10] {
    let mut gains = [0.0; 10];
    for (pair, &control) in gains.chunks_exact_mut(2).zip(&params[1..6]) {
        pair[0] = (f64::from(control) * 2.0).sqrt();
    }
    for i in (1..9).step_by(2) {
        gains[i] = (gains[i - 1] + gains[i + 1]) * 0.5;
    }
    gains[9] = gains[8];
    gains
}

pub(crate) struct Speaker {
    low: [Pole; 35],
    high: [Pole; 35],
}

impl Default for Speaker {
    fn default() -> Self {
        Self {
            low: [Pole::default(); 35],
            high: [Pole::default(); 35],
        }
    }
}

impl Speaker {
    pub(crate) fn process(&mut self, mut x: f64, low: f64, high: f64) -> f64 {
        let mut bass = x;
        let depth = 3.0 + low * 32.0;
        for pole in &mut self.low[..depth.ceil() as usize] {
            bass = pole.process(bass, low);
            x -= bass * (1.0 / depth);
        }
        for pole in &mut self.high[..(3.0 + high * 32.0).ceil() as usize] {
            x = pole.process(x, high);
        }
        x
    }
}

#[derive(Default)]
pub(crate) struct Gate {
    negative: bool,
    crossing: i32,
    release: f64,
    level: f64,
}

impl Gate {
    pub(crate) fn track(&mut self, x: f64, threshold: f64) {
        if x > 0.0 {
            if self.negative {
                self.crossing = 66;
            }
            self.negative = false;
        } else {
            self.crossing = (self.crossing + 1).min(220);
            self.negative = true;
        }
        let trigger = if self.level == 0.0 {
            x.abs() > threshold && self.release == 0.0
        } else {
            x.abs() > threshold * 1.1 && self.release < f64::from(self.crossing)
        };
        self.release = if trigger {
            f64::from(self.crossing)
        } else {
            (self.release - 0.028331119964586).max(0.0)
        };
    }

    pub(crate) fn apply(&mut self, x: f64) -> f64 {
        self.level = self.release.min(1.0);
        if self.level == 0.0 {
            0.0
        } else if self.level == 1.0 {
            x
        } else {
            x * self.level + (1.0 - x.abs().cos()).copysign(x) * (1.0 - self.level)
        }
    }
}
