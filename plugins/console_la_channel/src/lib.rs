//! ConsoleLAChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass, bit_shift,
    console::{curve, m, strip::LinearControl},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use std::f64::consts::FRAC_PI_2;

use airwindows_dsp::{
    delay::{FractionalTap, Hull},
    pear::Tuning,
};

#[derive(Debug)]
struct Settings {
    taps: [FractionalTap; 3],
    bass_frequency: Tuning,
    treble: f64,
    warp: f64,
}

impl Settings {
    fn new(rate: f64, treble: f32) -> Self {
        let scale = math::scale(rate);
        Self {
            taps: Hull::taps(scale),
            bass_frequency: Tuning::new(0.024, rate),
            treble: m::shelf(f64::from(treble)),
            warp: bass::warp(scale),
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
    hull: Hull,
    bass: [m::BassSplit; 2],
}

impl Equalizer {
    fn process(&mut self, input: [f64; 2], mid: f64, bass: f64, settings: &Settings) -> [f64; 2] {
        let body = self.hull.process(input, &settings.taps);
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
    pan: ramp::Gains<2>,
    block_tail: usize,
    noise: noise::Stereo,
    eq: Equalizer,
    sub: bass::Filter<3>,
    mid: LinearControl,
    bass: LinearControl,
    gain: LinearControl,
}

impl Kernel<5> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [treble, mid, bass, pan, fader] = *params;
        let settings = Settings::new(sample_rate, treble);
        let pan = bit_shift::pan(0, pan);
        self.mid.set(m::shelf(f64::from(mid)));
        self.bass.set(m::shelf(f64::from(bass)));
        self.gain.set(f64::from(fader) * 2.0);
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let mid = self.mid.at(ramp);
            let bass = self.bass.at(ramp);
            let gain = self.gain.at(ramp);
            let eq = self.eq.process(input, mid, bass, &settings);
            let pan = self.pan.follow(pan, sample_rate);
            let panned = std::array::from_fn(|ch| eq[ch] * pan[ch] * gain);
            let sub = self.sub.at_rate(panned, 0.0011, settings.warp);
            let output = std::array::from_fn(|ch| curve::seven_channel(panned[ch] + sub[ch]));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_rates_keep_the_bass_split_and_hull_in_phase() {
        for scale in [1., 2., 3., 4.] {
            let settings = Settings::new(44100. * scale, 0.5);
            assert_eq!(settings.bass_frequency.frequency, 0.024);
            let mut reference = Hull::default();
            let mut actual = Hull::default();
            for i in 0..48 {
                let x = if i == 0 { 1. } else { 0. };
                let y = actual.process([x, 0.], &settings.taps);
                let expected = if i % scale as usize == 0 {
                    reference.process([x, 0.], &Hull::taps(1.))
                } else {
                    [0.; 2]
                };
                assert_eq!(y, expected);
            }
        }
    }
}
