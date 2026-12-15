//! BassKit · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BassKit",
    "rsbskt",
    &[
        Parameter::new("Drive", 0.5),
        Parameter::new("Voicing", 0.5),
        Parameter::new("BassOut", 0.5).linear(-1.0, 1.0),
        Parameter::new("SubOut", 0.5).linear(-1.0, 1.0),
    ],
);

struct State {
    drive: [f64; 2],
    highpass: [f64; 22],
    head: [f64; 3],
    head_cut: [f64; 2],
    sub_cut: f64,
    sub_filter: [f64; 2],
    sub: [f64; 3],
    output: [f64; 3],
    phase: usize,
    envelope: f64,
    was_negative: bool,
    octave: bool,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            drive: [0.0; 2],
            highpass: [0.0; 22],
            head: [0.0; 3],
            head_cut: [0.0; 2],
            sub_cut: 0.0,
            sub_filter: [0.0; 2],
            sub: [0.0; 3],
            output: [0.0; 3],
            phase: 0,
            envelope: 1.0,
            was_negative: false,
            octave: false,
            noise: Default::default(),
        }
    }
}

fn lowpass(state: &mut f64, x: f64, amount: f64) -> f64 {
    *state = *state * (1.0 - amount) + x * amount;
    *state
}
fn highpass(states: &mut [f64], mut x: f64, amount: f64) -> f64 {
    for state in states {
        x -= lowpass(state, x, amount);
    }
    x
}

struct Excitation {
    phase: usize,
    frequency: f64,
    damping: f64,
    scatter: f64,
}
impl Excitation {
    fn resonate(&self, bank: &mut [f64; 3], drive: f64) -> f64 {
        // The original selector starts one sample before the first active phase.
        if self.phase == 0 {
            return drive;
        }
        let i = self.phase - 1;
        bank[i] += drive;
        math::cubic_feedback(&mut bank[i], self.frequency);
        let mut weights = [self.scatter / 2.0; 3];
        weights[i] = 1.0 - self.scatter;
        let mut result = weights[0] * bank[0] + weights[1] * bank[1] + weights[2] * bank[2];
        if result > 0.0 {
            result -= self.damping;
        }
        if result < 0.0 {
            result += self.damping;
        }
        bank[i] = result;
        result
    }
}

impl State {
    fn track_octave(&mut self, signal: f64) {
        self.envelope = (self.envelope + (signal * 10.0).abs() - 0.001).clamp(0.0, 1.0);
        if signal > 0.0 && self.was_negative {
            self.octave = !self.octave;
        }
        self.was_negative = signal <= 0.0;
    }

    fn sub_bass(&mut self, head: f64, excitation: &Excitation, cut: f64) -> f64 {
        let frequency = excitation.frequency;
        let mut sub = head - lowpass(&mut self.sub_cut, head, cut);
        for stage in &mut self.sub_filter {
            sub = lowpass(stage, sub, frequency);
        }
        sub = if self.octave { sub.abs() } else { -sub.abs() };
        sub = excitation.resonate(&mut self.sub, sub);
        sub = lowpass(&mut self.output[0], sub, frequency);
        sub = lowpass(&mut self.output[1], sub, cut);
        lowpass(&mut self.output[2], sub, cut)
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, voice, bass, sub] = params.map(f64::from);
        let gain = drive * 0.1;
        let frequency = (voice * 0.1 + 0.02) / math::scale(rate);
        let cut = frequency / 44.1;
        let level = |x: f64| {
            let x = x * 2.0 - 1.0;
            x * x.abs()
        };
        let bass_gain = level(bass);
        let sub_gain = level(sub) * 4.0;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut mono = (input[0] + input[1]) / 2.0;
            for stage in &mut self.drive {
                mono = lowpass(stage, mono, frequency);
            }
            self.track_octave(mono);
            let excitation = Excitation {
                phase: self.phase,
                frequency,
                damping: (1.0 - self.envelope) * 1e-5,
                scatter: f64::from(self.noise.left) / noise::UINT_MAX * 0.111,
            };
            let drive = highpass(&mut self.highpass, mono, cut) * gain;
            let head = if self.phase == 0 {
                0.0
            } else {
                excitation.resonate(&mut self.head, drive)
            };
            let head = highpass(&mut self.head_cut, head, cut);
            let sub = self.sub_bass(head, &excitation, cut);
            self.phase = self.phase % 3 + 1;
            let frame = input.map(|x| x + head * bass_gain + sub * sub_gain);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
