//! Desk-family slew saturation and optional level-dependent drive.
use crate::clip::SINE_LIMIT;

pub(crate) struct Response {
    gain: f64,
    slew: f64,
    comb: f64,
    balance: f64,
}

impl Response {
    pub(crate) fn new(scale: f64, gain: f64, slew: f64, comb: f64) -> Self {
        Self {
            gain,
            slew: slew * scale,
            comb: comb * scale,
            balance: 0.0001 / scale,
        }
    }
}

#[derive(Default)]
pub(crate) struct Desk {
    last: f64,
    output: f64,
    slew: f64,
}

fn saturate(x: f64) -> f64 {
    let value = if x.abs() > SINE_LIMIT {
        1.0
    } else {
        x.abs().sin()
    };
    if x > 0.0 {
        value
    } else {
        -value
    }
}

impl Desk {
    pub(crate) fn process(&mut self, dry: f64, sample: f64, response: &Response) -> f64 {
        let slew = saturate((sample - self.last) * response.slew) / response.slew;
        self.last = sample;
        self.output = self.output * (1.0 - response.balance) + sample * response.balance + slew;
        let comb = (dry * sample).abs().min(1.0);
        let mixed = self.output - self.slew * comb * response.comb;
        self.slew = slew;
        saturate(mixed * response.gain) / response.gain
    }
}

pub(crate) struct Envelope<const SIZE: usize> {
    history: Box<[[f64; 2]]>,
    cursor: usize,
    level: [f64; 2],
}

impl<const SIZE: usize> Default for Envelope<SIZE> {
    fn default() -> Self {
        Self {
            history: vec![[0.0; 2]; SIZE].into_boxed_slice(),
            cursor: 0,
            level: [0.0; 2],
        }
    }
}

impl<const SIZE: usize> Envelope<SIZE> {
    pub(crate) fn clear(&mut self) {
        self.history.fill([0.0; 2]);
        self.cursor = 0;
        self.level = [0.0; 2];
    }

    pub(crate) fn apply(&mut self, frame: [f64; 2], offset: usize, intensity: f64) -> [f64; 2] {
        let incoming = frame.map(|x| x.abs() * intensity);
        self.history[self.cursor % SIZE] = incoming;
        let leaving = self.history[(self.cursor + offset) % SIZE];
        self.cursor = if self.cursor == 0 {
            SIZE
        } else {
            self.cursor - 1
        };
        std::array::from_fn(|i| {
            let level = &mut self.level[i];
            *level += incoming[i] / offset as f64;
            *level -= leaving[i] / offset as f64;
            *level -= 1e-6;
            let clamp = (1.0 - (*level - 1.0).max(0.0)).max(0.5);
            *level = level.clamp(0.0, 1.0);
            let thickness = (1.0 - *level) * 2.0 - 1.0;
            let amount = thickness.abs();
            let phase = frame[i].abs().min(SINE_LIMIT);
            let shaped = if thickness > 0.0 {
                phase.sin()
            } else {
                1.0 - phase.cos()
            };
            (frame[i] * (1.0 - amount) + shaped.copysign(frame[i]) * amount) * clamp
        })
    }
}
