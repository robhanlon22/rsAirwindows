//! ConsoleLAChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, bass, bit_shift,
    console::{curve, m, strip::LinearControl},
    math, noise, ramp,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

use std::f64::consts::FRAC_PI_2;

// A mirrored 16-frame ring keeps every supported window contiguous
// even as the sample rate changes. All three passes use the same cursor.
#[derive(Debug, Default)]
struct Hull([[f64; 2]; 32]);
impl Hull {
    fn process(&mut self, input: [f64; 2], cursor: usize, length: usize, divisor: f64) -> [f64; 2] {
        self.0[cursor] = input;
        self.0[cursor + 16] = input;
        let (recent, earlier) = self.0[cursor..cursor + length].split_at(length / 2);
        let mut sum = [0.0; 2];
        for &[l, r] in recent {
            sum[0] += l * divisor;
            sum[1] += r * divisor;
        }
        sum = sum.map(|x| x + x * 0.125);
        for &[l, r] in earlier {
            sum[0] -= l * 0.125 * divisor;
            sum[1] -= r * 0.125 * divisor;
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
struct Equalizer {
    hull: [Hull; 3],
    cursor: usize,
    bass: [m::BassSplit; 2],
}

impl Equalizer {
    fn process(&mut self, input: [f64; 2], mid: f64, bass: f64, settings: &Settings) -> [f64; 2] {
        self.cursor = (self.cursor + 15) % 16;
        let mut body = input;
        for hull in &mut self.hull {
            body = hull.process(body, self.cursor, settings.length, settings.divisor);
        }
        std::array::from_fn(|ch| {
            let bottom = self.bass[ch].process(body[ch], settings.bass_frequency);
            let treble = shape(input[ch] - body[ch], settings.treble);
            let mid = shape((body[ch] - bottom).clamp(-1.0, 1.0), mid);
            let bass = shape(bottom.clamp(-1.0, 1.0), bass);
            bass + mid + treble
        })
    }
}

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    eq: Equalizer,
    sub: bass::Filter<3>,
    mid: LinearControl,
    bass: LinearControl,
    gain: LinearControl,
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
        self.mid.set(m::shelf(f64::from(mid)));
        self.bass.set(m::shelf(f64::from(bass)));
        self.gain.set(f64::from(fader) * 2.0);
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let mid = self.mid.at(ramp);
            let bass = self.bass.at(ramp);
            let gain = self.gain.at(ramp);
            let eq = self.eq.process(input, mid, bass, &settings);
            let panned = std::array::from_fn(|ch| eq[ch] * pan[ch] * gain);
            let sub = self.sub.process(panned, settings.sub_trim);
            let output = std::array::from_fn(|ch| curve::seven_channel(panned[ch] + sub[ch]));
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
            let cursor = (16 - i) % 16;
            assert_eq!(
                hull.process([x, 0.0], cursor, settings.length, settings.divisor),
                [expected, 0.0]
            );
        }
    }
}
