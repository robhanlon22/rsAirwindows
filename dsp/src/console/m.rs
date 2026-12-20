//! ConsoleMC and ConsoleMD split treble and bass with Pear filters,
//! then add a sample-rate-spaced FIR peak to the middle band.
use super::{curve, strip::LinearControl};
use crate::{
    bit_shift, clip,
    pear::{Pole, Tuning},
    slew,
};
use std::f64::consts::FRAC_PI_2;

/// ConsoleMC and ConsoleMD share a decoder, a slew limit and a master
/// gain applied before and after each stage. The outer continuous ramp
/// already supplies the target for each tick, including strip gains.
#[derive(Debug, Default)]
pub struct Master {
    gain: LinearControl,
    previous: [f64; 2],
    threshold: f64,
}

impl Master {
    #[inline]
    pub fn prepare(&mut self, master: f32, scale: f64) {
        self.gain.set(f64::from(master.sqrt()));
        self.threshold = 0.5171104 / scale;
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        // Retain endpoint interpolation for the sign of a zero master.
        let gain = self.gain.at(crate::ramp::Ramp::END);
        self.previous = std::array::from_fn(|i| {
            let decoded = curve::seven_buss(input[i] * gain) * gain;
            // Measure against the previous output before clamping the
            // reference used for this sample's cosine limit.
            let change = decoded - self.previous[i];
            // cos(reference) is at least cos(1) > 0.5 after the clamp.
            // Small changes always pass this limiter unchanged.
            if change.abs() <= self.threshold * 0.5 {
                return decoded;
            }
            let reference = self.previous[i].clamp(-1.0, 1.0);
            slew::limit(decoded, reference, change, self.threshold * reference.cos())
        });
        self.previous.map(|x| x * gain)
    }
}

/// ConsoleLA uses the same shelf control law with a different waveshaper.
pub fn shelf(control: f64) -> f64 {
    let gain = control * 6.0 - 3.0;
    if gain < 0.0 { gain / 3.0 } else { gain }
}

fn shape(mut x: f64, amount: f64, boosts: [f64; 3]) -> f64 {
    if amount < 0.0 {
        x = x.clamp(-1.0, 1.0);
        let wet = (-amount).min(1.0);
        let cut = if x > 0.0 {
            1.0 - x.cos()
        } else {
            -1.0 + (-x).cos()
        };
        return x * (1.0 - wet) + cut * wet.sin();
    }
    for (i, boost) in boosts.into_iter().enumerate() {
        let wet = (amount - i as f64).min(1.0);
        if wet <= 0.0 {
            break;
        }
        x = x * (1.0 - wet) + (x * FRAC_PI_2).sin() * wet * boost;
    }
    x
}

/// ConsoleLA has a different treble split but the same five-pole bass split.
#[derive(Debug, Default)]
pub struct BassSplit([Pole; 5]);

impl BassSplit {
    #[inline]
    pub fn process(&mut self, mut low: f64, frequency: Tuning) -> f64 {
        for pole in &mut self.0 {
            low = frequency.apply(pole, low);
        }
        low
    }
}

/// Four fast Pear sections form a short, fixed impulse. At frame 60
/// the residual is below double precision. Project the whole response
/// once, so the high and low bands recombine at the original phase.
#[derive(Debug, Default)]
struct Crossover {
    body: crate::delay::Fir<128>,
    weights: crate::delay::Weights<128>,
    rate: f64,
}
impl Crossover {
    fn prepare(&mut self, rate: f64) {
        if self.rate == rate {
            return;
        }
        self.rate = rate;
        let mut poles: [Pole; 4] = Default::default();
        self.weights = crate::delay::Weights::new(
            rate / DESIGN_RATE,
            (0..62).map(|i| {
                let mut x = if i == 0 { 1. } else { 0. };
                for pole in &mut poles {
                    x = pole.process(x, 0.4265);
                }
                x
            }),
        );
    }
}

use crate::delay::MidPeak;

/// The MC and MD session rate selects the second Pear bank and a
/// two-sample FIR stride. The sub trim uses the continuous rate ratio.
pub const DESIGN_RATE: f64 = 96000.;
pub const SUB_SCALE: f64 = 44100. / DESIGN_RATE;

#[derive(Debug, Default)]
pub struct Strip {
    pan: crate::ramp::Gains<2>,
    crossover: Crossover,
    splits: [BassSplit; 2],
    mid: MidPeak,
}

#[derive(Debug)]
pub struct Settings {
    bass_frequency: Tuning,
    treble: f64,
    bass: f64,
    gain: f64,
    pan: [f64; 2],
}

impl Settings {
    #[inline]
    pub fn treble(&self, input: [f64; 2]) -> [f64; 2] {
        input.map(|x| shape(x, self.treble, [1.0; 3]))
    }

    pub fn mix(&self, treble: [f64; 2], mid: [f64; 2], bass: [f64; 2]) -> [f64; 2] {
        mix(treble, mid, bass, self.pan)
    }
}

fn mix(treble: [f64; 2], mid: [f64; 2], bass: [f64; 2], pan: [f64; 2]) -> [f64; 2] {
    std::array::from_fn(|ch| clip::sine((bass[ch] + mid[ch] + treble[ch]) * pan[ch]))
}

impl Strip {
    #[inline]
    fn mix(
        &mut self,
        treble: [f64; 2],
        mid: [f64; 2],
        bass: [f64; 2],
        settings: &Settings,
        rate: f64,
    ) -> [f64; 2] {
        let pan = self.pan.follow(settings.pan, rate);
        mix(treble, mid, bass, pan)
    }

    #[inline]
    pub fn prepare(&mut self, rate: f64, params: &[f32; 6]) -> Settings {
        let [treble, frequency, amount, bass, pan, fader] = *params;
        self.mid.peak(
            rate,
            (f64::from(frequency) + 0.16).powf(3.),
            f64::from(amount).powf(2.),
        );
        self.crossover.prepare(rate);
        Settings {
            bass_frequency: Tuning::at(0.013456, rate, DESIGN_RATE),
            treble: shelf(f64::from(treble)),
            bass: shelf(f64::from(bass)),
            gain: f64::from(fader) * 2.0,
            pan: bit_shift::pan(0, pan),
        }
    }

    #[inline]
    fn split(
        &mut self,
        [l, r]: [f64; 2],
        [body_l, body_r]: [f64; 2],
        settings: &Settings,
    ) -> [[f64; 2]; 3] {
        let bl = self.splits[0].process(body_l, settings.bass_frequency);
        let br = self.splits[1].process(body_r, settings.bass_frequency);
        let treble = [l - body_l, r - body_r];
        let mid = [body_l - bl, body_r - br];
        let bass = [bl, br].map(|x| shape(x.clamp(-1.0, 1.0), settings.bass, [1.6, 1.4, 1.2]));
        [treble, mid, bass]
    }

    /// The input follows the noise generator at each frame. Keep both
    /// filters in tap order, even when the host splits a control run.
    #[inline]
    pub fn frames(
        &mut self,
        channels: [&mut [f64]; 2],
        settings: &Settings,
        rate: f64,
        noise: &mut crate::noise::Stereo,
        precision: crate::Precision,
        mut shape_bands: impl FnMut([f64; 2], [f64; 2]) -> ([f64; 2], [f64; 2]),
    ) {
        let [left, right] = channels;
        let (lp, lt) = left.as_chunks_mut::<2>();
        let (rp, rt) = right.as_chunks_mut::<2>();
        let input = |seeds: &crate::noise::Stereo, l, r| {
            seeds.high_gain_input(l, r).map(|x| x * settings.gain)
        };
        for (l, r) in lp.iter_mut().zip(rp) {
            // The second input uses the seed produced by the first output.
            // Only the actual outputs advance the persistent generators.
            let mut next = noise.clone();
            next.advance();
            let a = input(noise, l[0], r[0]);
            let b = input(&next, l[1], r[1]);
            let [x, y] = self
                .crossover
                .body
                .process_pair([a, b], &self.crossover.weights);
            let [ta, ma, ba] = self.split(a, x, settings);
            let [tb, mb, bb] = self.split(b, y, settings);
            let [ma, mb] = self.mid.process_pair([ma, mb]);
            for (i, (treble, mid, bass)) in [(ta, ma, ba), (tb, mb, bb)].into_iter().enumerate() {
                let (treble, bass) = shape_bands(treble, bass);
                let output = self.mix(treble, mid, bass, settings, rate);
                [l[i], r[i]] = noise.output(output, precision);
            }
        }
        if let ([l], [r]) = (lt, rt) {
            let x = input(noise, *l, *r);
            let body = self.crossover.body.process(x, &self.crossover.weights);
            let [treble, mid, bass] = self.split(x, body, settings);
            let mid = self.mid.process(mid);
            let (treble, bass) = shape_bands(treble, bass);
            let output = self.mix(treble, mid, bass, settings, rate);
            [*l, *r] = noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_negative_zero_edit_keeps_the_interpolated_zero_sign() {
        let mut master = Master::default();
        master.prepare(1., DESIGN_RATE / 44100.);
        master.prepare(-0., DESIGN_RATE / 44100.);
        let output = master.process([1., -1.]);
        assert_eq!(output.map(f64::to_bits), [0., -0.].map(f64::to_bits));
    }

    #[test]
    fn small_slew_shortcut_matches_the_clamped_cosine_limit() {
        let mut master = Master::default();
        master.prepare(1., DESIGN_RATE / 44100.);
        for i in -160..=160 {
            let previous = f64::from(i) * 0.01;
            master.previous = [previous; 2];
            let input = [previous, 0.73];
            let reference = previous.clamp(-1., 1.);
            let expected = input.map(|x| {
                let y = curve::seven_buss(x);
                slew::limit(
                    y,
                    reference,
                    y - previous,
                    master.threshold * reference.cos(),
                )
            });
            assert_eq!(master.process(input), expected);
        }
    }

    #[test]
    fn two_frame_strips_keep_the_noise_sequence_on_odd_runs() {
        for rate in [DESIGN_RATE, 192000.] {
            let mut paired = Strip::default();
            let mut single = Strip::default();
            let mut a = crate::noise::Stereo::default();
            let mut b = a.clone();
            for frames in [127, 1, 64, 13, 256, 31] {
                let params = [0.68, 0.5, frames as f32 / 256., 0.23, 0.1, 0.73];
                let settings = paired.prepare(rate, &params);
                let mut channels = [[0.; 256]; 2];
                channels[0][0] = 0.5;
                let [left, right] = &mut channels;
                paired.frames(
                    [&mut left[..frames], &mut right[..frames]],
                    &settings,
                    rate,
                    &mut a,
                    crate::Precision::Single,
                    |t, b| (settings.treble(t), b),
                );
                let settings = single.prepare(rate, &params);
                for i in 0..frames {
                    let mut l = [if i == 0 { 0.5 } else { 0. }];
                    let mut r = [0.];
                    single.frames(
                        [&mut l, &mut r],
                        &settings,
                        rate,
                        &mut b,
                        crate::Precision::Single,
                        |t, x| (settings.treble(t), x),
                    );
                    assert_eq!(
                        [left[i], right[i]].map(f64::to_bits),
                        [l[0], r[0]].map(f64::to_bits)
                    );
                }
                assert_eq!([a.left, a.right], [b.left, b.right]);
            }
        }
    }

    #[test]
    fn enabling_the_longest_mid_filter_recalls_dry_history_across_wrap() {
        let mut peak = MidPeak::default();
        let frequency = 0.66_f64.powf(3.);
        peak.peak(192000., frequency, 0.);
        for _ in 0..511 {
            peak.process([0.0; 2]);
        }
        peak.process([1.0, 0.0]);
        for _ in 1..252 {
            peak.process([0.0; 2]);
        }
        peak.peak(192000., frequency, 1.);
        // First frame of the 384-frame transition, on the second half of tap 63.
        let expected =
            (63. * frequency).cos() * frequency * (FRAC_PI_2 / 64.).sin() * 0.5 * (1. / 384.);
        assert_ne!(expected, 0.0);
        assert_eq!(peak.process([0.0; 2]), [expected, 0.0]);
    }
}
