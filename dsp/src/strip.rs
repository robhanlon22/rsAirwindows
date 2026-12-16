//! Common channel strip circuitry. The host effect chooses where to take
//! the EQ reference sample and which clocks keep running during bypass.
use crate::{clip::SINE_LIMIT, math, stages::Idle};

fn integrate(state: &mut f64, input: f64, amount: f64) -> f64 {
    *state = *state * (1.0 - amount) + input * amount;
    *state
}

#[derive(Debug)]
pub struct Tone {
    density: [f64; 3],
    treble: f64,
    bass: f64,
}

fn treble_khz(control: f32) -> f64 {
    f64::from(control * control) * 15.0 + 1.0
}
fn bass_hz(control: f32) -> f64 {
    f64::from(control * control) * 1570.0 + 30.0
}

impl Tone {
    pub fn new(rate: f64, levels: [f32; 3], high: f32, low: f32) -> Self {
        Self {
            density: levels
                .map(|level| 10.0_f64.powf((f64::from(level) * 12.0 - 6.0) / 20.0) - 1.0),
            treble: treble_khz(high) * 1000.0 / rate,
            bass: bass_hz(low) * 10.0 / rate,
        }
    }
    pub fn active(&self) -> bool {
        self.density != [0.0; 3]
    }
}

#[derive(Debug, Default)]
pub struct Equalizer {
    last: f64,
    phase: usize,
    triplet: [f64; 3],
    high: [f64; 6],
    low: [f64; 6],
}

impl Equalizer {
    pub fn advance(&mut self, input: f64) -> f64 {
        self.phase = (self.phase + 1) % 3;
        std::mem::replace(&mut self.last, input)
    }

    /// CStrip2 alternates banks only while compressing. Seed the
    /// dormant lane from the live one before switching banks again.
    pub fn resume_alternation(&mut self, live: usize) {
        self.high[3 + (live ^ 1)] = self.high[3 + live];
        self.low[3 + (live ^ 1)] = self.low[3 + live];
    }

    fn excite_treble(&mut self, difference: f64, intensity: f64) -> f64 {
        self.triplet[self.phase] += difference;
        self.triplet[(self.phase + 2) % 3] -= difference;
        let correction = self.triplet[self.phase] * intensity;
        for cell in &mut self.triplet {
            *cell /= 2.0;
        }
        correction
    }

    fn shape_band(sample: f64, density: f64) -> f64 {
        let x = sample * (density + 1.0);
        let angle = (x.abs() * SINE_LIMIT).min(SINE_LIMIT);
        let shaped = if density > 0.0 {
            angle.sin()
        } else {
            1.0 - angle.cos()
        };
        let mix = density.abs();
        if x > 0.0 {
            x * (1.0 - mix) + shaped * mix
        } else {
            x * (1.0 - mix) - shaped * mix
        }
    }

    pub fn process(&mut self, signal: f64, previous: f64, bank: usize, tone: &Tone) -> f64 {
        let [treble, mid, bass] = tone.density;
        let mut high = signal - integrate(&mut self.high[self.phase], signal, tone.treble);
        let mut low = integrate(&mut self.low[self.phase], signal, tone.bass);
        high += self.excite_treble(previous - signal, -treble);
        // Follow the three-phase crossover with a half-rate pair and a
        // full-rate section. The mid band is what the two paths leave behind.
        for i in [3 + bank, 5] {
            high -= integrate(&mut self.high[i], high, tone.treble);
            low = integrate(&mut self.low[i], low, tone.bass);
        }
        Self::shape_band(signal - low - high, mid)
            + Self::shape_band(high, treble)
            + Self::shape_band(low, bass)
    }
}

#[derive(Debug)]
pub struct Cuts {
    high: Option<f64>,
    low: Option<f64>,
    pub output: f64,
}

impl Cuts {
    pub fn new(rate: f64, lowpass: f32, highpass: f32, output: f32) -> Self {
        let high = bass_hz(highpass);
        let low = treble_khz(lowpass);
        Self {
            high: (high > 30.01).then_some(high / rate),
            low: (low < 15.99).then_some((low * 0.0188 + 0.7).min(1.0)),
            output: 10.0_f64.powf((f64::from(output) * 36.0 - 18.0) / 20.0),
        }
    }
}

#[derive(Debug, Default)]
pub struct Filters {
    pub eq: Equalizer,
    eq_idle: Idle,
    high_idle: Idle,
    low_idle: Idle,
    highpass: [[f64; 4]; 2],
    high_tail: [f64; 2],
    lowpass: [[f64; 5]; 2],
    low_tail: f64,
}

impl Filters {
    pub fn prepare(&mut self, cuts: &Cuts, tone: &Tone, frames: usize) {
        if self.high_idle.resumed(cuts.high.is_some(), frames) {
            self.highpass = Default::default();
            self.high_tail = Default::default();
        }
        if self.low_idle.resumed(cuts.low.is_some(), frames) {
            self.lowpass = Default::default();
            self.low_tail = 0.;
        }
        if self.eq_idle.resumed(tone.active(), frames) {
            // CStrip and EQ keep clocking the input reference and phase
            // while the bands are flat. Discard only the inactive histories.
            self.eq.triplet = Default::default();
            self.eq.high = Default::default();
            self.eq.low = Default::default();
        }
    }

    pub fn highpass(&mut self, mut sample: f64, bank: usize, cuts: &Cuts) -> f64 {
        if let Some(amount) = cuts.high {
            for stage in self.highpass[bank].iter_mut().chain(&mut self.high_tail) {
                sample -= integrate(stage, sample, amount);
            }
        }
        sample
    }

    pub fn lowpass(&mut self, mut sample: f64, bank: usize, cuts: &Cuts) -> f64 {
        if let Some(amount) = cuts.low {
            for stage in &mut self.lowpass[bank] {
                sample = integrate(stage, sample, amount);
            }
            // Only the first of the two final blends is retained as history.
            integrate(&mut self.low_tail, sample, amount);
            sample = self.low_tail * (1.0 - amount) + sample * amount;
        }
        sample * cuts.output
    }
}

#[derive(Debug)]
pub struct Compression {
    gain: f64,
    makeup: f64,
    speed: f64,
}

impl Compression {
    pub fn new(rate: f64, amount: f32, speed: f32) -> Self {
        let gain = f64::from(amount).powf(4.0) * 35.0 + 1.0;
        Self {
            gain,
            makeup: (gain - 1.0) / 1.2 + 1.0,
            speed: (0.008 * f64::from(speed).powf(2.0) + 0.0004) / math::scale(rate),
        }
    }
    pub fn active(&self) -> bool {
        self.gain > 1.0
    }
}

#[derive(Debug)]
struct Detector {
    last: f64,
    target: f64,
    gain: [f64; 2],
}

impl Default for Detector {
    fn default() -> Self {
        Self {
            last: 0.0,
            target: 1.0,
            gain: [1.0; 2],
        }
    }
}

impl Detector {
    fn track(&mut self, sample: f64, bank: usize, update: bool, speed: f64) -> f64 {
        const WEIGHT: f64 = 0.6180339887498949;
        let level = (sample * WEIGHT + self.last * (1.0 - WEIGHT) + 1.0).max(0.0);
        self.last = sample;
        self.target = crate::linked::butter::detector_target(self.target, level, speed);
        if update {
            integrate(&mut self.gain[bank], (1.0 / self.target).powf(2.0), speed);
        }
        self.gain[bank] * (level / 2.0).min(1.0)
    }
}

#[derive(Debug, Default)]
pub struct Compressor {
    positive: Detector,
    negative: Detector,
}
impl Compressor {
    pub fn compress(&mut self, input: f64, bank: usize, settings: &Compression) -> f64 {
        let x = input * settings.gain;
        let positive = self.positive.track(x, bank, x > 0.0, settings.speed);
        let negative = self.negative.track(-x, bank, x <= 0.0, settings.speed);
        x * (positive + negative) / settings.makeup
    }
}
