//! ConsoleLAChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, bit_shift,
    console::{curve, m},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ConsoleLAChannel",
    "rsclac",
    &[
        Parameter::new("Treble", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);
use std::f64::consts::FRAC_PI_2;

// The longest window is 16 frames. Each pass uses only its own history.
#[derive(Debug, Default)]
struct Hull {
    history: [f64; 16],
}

impl Hull {
    fn process(&mut self, input: f64, length: usize, divisor: f64) -> f64 {
        self.history.rotate_right(1);
        self.history[0] = input;
        let (recent, earlier) = self.history[..length].split_at(length / 2);
        let mut sum = 0.0;
        for &x in recent {
            sum += x * divisor;
        }
        sum += sum * 0.125;
        for &x in earlier {
            sum -= x * 0.125 * divisor;
        }
        sum
    }
}

#[derive(Debug)]
struct Settings {
    length: usize,
    divisor: f64,
    bass_frequency: f64,
    treble: f64,
    sub_trim: f64,
}

impl Settings {
    fn new(rate: f64, treble: f32) -> Self {
        let scale = math::scale(rate);
        let spacing = (scale.floor() as usize).clamp(1, 4);
        let length = 4 * spacing;
        // The fourth spacing widens the Hull filters but returns the
        // bass split to its original coefficient.
        let bass_frequency = match spacing {
            2 => 0.012,
            3 => 0.006,
            _ => 0.024,
        };
        Self {
            length,
            divisor: 2.0 / length as f64,
            bass_frequency,
            treble: m::shelf(f64::from(treble)),
            sub_trim: 0.0011 / scale,
        }
    }
}

fn shape(x: f64, amount: f64) -> f64 {
    if amount > 0.0 {
        x * (1.0 - amount.min(1.0)) + (x * FRAC_PI_2).sin() * amount
    } else if amount < 0.0 {
        let x = x.clamp(-1.0, 1.0);
        let wet = (-amount).min(1.0);
        let cut = if x > 0.0 {
            1.0 - (x * wet).cos()
        } else {
            -1.0 + (-x * wet).cos()
        };
        x * (1.0 - wet) + cut * (1.0 - wet)
    } else {
        x
    }
}

#[derive(Debug, Default)]
struct Channel {
    hull: [Hull; 3],
    bass: m::BassSplit,
    sub: [f64; 3],
}

impl Channel {
    fn equalize(&mut self, input: f64, mid: f64, bass: f64, settings: &Settings) -> f64 {
        let mut body = input;
        for hull in &mut self.hull {
            body = hull.process(body, settings.length, settings.divisor);
        }
        let bottom = self.bass.process(body, settings.bass_frequency);
        let treble = shape(input - body, settings.treble);
        let mid = shape((body - bottom).clamp(-1.0, 1.0), mid);
        let bass = shape(bottom.clamp(-1.0, 1.0), bass);
        bass + mid + treble
    }

    fn output(&mut self, input: f64, trim: f64) -> f64 {
        let mut sub = input * trim;
        for stage in &mut self.sub {
            sub = math::bass_stage(stage, sub);
        }
        let x = (input + sub.clamp(-0.25, 0.25) * 16.0).clamp(-1.097, 1.097);
        curve::spiral(x) * 0.8 + x.sin() * 0.2
    }
}

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
    mid: f64,
    bass: f64,
    gain: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: Default::default(),
            channels: Default::default(),
            mid: 0.0,
            bass: 0.0,
            gain: 1.0,
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, mid, bass, pan, fader] = *params;
        let settings = Settings::new(sample_rate, treble);
        let pan = bit_shift::pan(0, pan);
        let old_mid = std::mem::replace(&mut self.mid, m::shelf(f64::from(mid)));
        let old_bass = std::mem::replace(&mut self.bass, m::shelf(f64::from(bass)));
        let old_gain = std::mem::replace(&mut self.gain, f64::from(fader) * 2.0);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let mid = ramp.between(old_mid, self.mid);
            let bass = ramp.between(old_bass, self.bass);
            let gain = ramp.between(old_gain, self.gain);
            let output = std::array::from_fn(|ch| {
                let eq = self.channels[ch].equalize(input[ch], mid, bass, &settings);
                self.channels[ch].output(eq * pan[ch] * gain, settings.sub_trim)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_rates_keep_the_widest_hull_and_original_bass_split() {
        let settings = Settings::new(192000.0, 0.5);
        assert_eq!(settings.length, 16);
        assert_eq!(settings.bass_frequency, 0.024);
        let mut hull = Hull::default();
        for i in 0..17 {
            let x = if i == 0 { 1.0 } else { 0.0 };
            let expected = match i {
                0..8 => 1.125 / 8.0,
                8..16 => -0.125 / 8.0,
                _ => 0.0,
            };
            assert_eq!(hull.process(x, settings.length, settings.divisor), expected);
        }
    }
}
