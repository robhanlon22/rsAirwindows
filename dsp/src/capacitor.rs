//! Three pairs of one-pole filters per sample. The first pair runs at
//! full rate, the next two alternate, and the last three rotate.
#[derive(Debug, Default)]
pub(crate) struct Bank {
    rotation: Rotation,
    channels: [[Pair; 6]; 2],
}

#[derive(Debug, Default)]
struct Pair {
    highpass: f64,
    lowpass: f64,
}

impl Pair {
    fn process(&mut self, mut sample: f64, low: f64, high: f64) -> f64 {
        self.highpass = self.highpass * (1.0 - high) + sample * high;
        sample -= self.highpass;
        self.lowpass = self.lowpass * (1.0 - low) + sample * low;
        self.lowpass
    }
}

impl Bank {
    pub(crate) fn process(&mut self, input: [f64; 2], low: [f64; 2], high: [f64; 2]) -> [f64; 2] {
        let stages = self.rotation.advance();
        std::array::from_fn(|ch| {
            let mut sample = input[ch];
            for i in stages {
                sample = self.channels[ch][i].process(sample, low[ch], high[ch]);
            }
            sample
        })
    }
}

/// The larger a control change, the faster we move toward its new value.
pub(crate) struct Controls {
    last: [f64; 3],
    current: [f64; 3],
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            last: [1000.0; 3],
            current: [1.0, 0.0, 1.0],
        }
    }
}

impl Controls {
    pub(crate) fn chase(&mut self, low: f64, high: f64, wet: f64) -> [f64; 3] {
        let target = [low.powf(2.0), high.powf(2.0), wet];
        let speeds = std::array::from_fn(|i| 300.0 / ((self.last[i] - target[i]).abs() + 1.0));
        self.last = target;
        speeds
    }
    pub(crate) fn advance(&mut self, speeds: [f64; 3]) -> [f64; 3] {
        self.current = std::array::from_fn(|i| {
            (self.current[i] * speeds[i] + self.last[i]) / (speeds[i] + 1.0)
        });
        self.current
    }
}

#[derive(Debug, Default)]
pub(crate) struct Rotation(usize);
impl Rotation {
    pub(crate) fn advance(&mut self) -> [usize; 3] {
        self.0 = (self.0 + 1) % 6;
        [0, 1 + self.0 % 2, 3 + self.0 % 3]
    }
}
