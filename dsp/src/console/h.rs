//! ConsoleH's two parallel equalizers. The detector listens to their input,
//! while makeup gain applies to each return before crossfading.
use super::x2::Dynamics;
use crate::{
    biquad::TransposedState,
    filters::{Coefficients, Feedback, Lowpass, crush},
    stages::{DampedIdle, Resume, release_gain},
};

#[derive(Debug, Default)]
struct Crossover {
    frequency: f64,
    biquad: Coefficients,
    poles: [TransposedState; 2],
    decay: f64,
    tail: [f64; 2],
}

impl Crossover {
    fn tune(&mut self, frequency: f64) {
        if self.frequency == frequency {
            return;
        }
        self.frequency = frequency;
        let next = Coefficients::tune::<Lowpass>(frequency, 1.0);
        Feedback::transfer(self.biquad.feedback, next.feedback, &mut self.poles);
        self.biquad = next;
        let k = 2.0 - (std::f64::consts::TAU * frequency).cos();
        self.decay = -(k * k - 1.0).sqrt() + k;
    }

    fn split(&mut self, input: f64, channel: usize) -> f64 {
        self.poles[channel].filter(input, self.biquad)
    }

    fn finish(&mut self, input: f64, channel: usize) -> f64 {
        let tail = &mut self.tail[channel];
        *tail = *tail * self.decay + input * (1.0 - self.decay);
        *tail
    }
}

/// Two passes of the three-band mix, with biquads first and one-poles second.
#[derive(Debug, Default)]
pub struct SmoothEq {
    idle: DampedIdle,
    high: Crossover,
    low: Crossover,
    gains: [f64; 3],
}

impl SmoothEq {
    pub fn tune(&mut self, gains: [f64; 3], rate: f64, frames: usize, quiet: [usize; 2]) {
        self.gains = gains.map(|control| {
            let x = (control - 0.5) * 2.0;
            1.0 + x * x.abs() * x.abs()
        });
        match self.idle.advance(self.gains != [1.0; 3], frames, quiet) {
            Resume::Reset => {
                self.high = Crossover::default();
                self.low = Crossover::default();
            }
            Resume::Release(missed) => {
                for (ch, frames) in missed.into_iter().enumerate() {
                    if frames > 0 {
                        let gain = release_gain(frames);
                        for band in [&mut self.high, &mut self.low] {
                            band.poles[ch].decay(gain);
                            band.tail[ch] = crate::noise::flush_tiny(band.tail[ch] * gain);
                        }
                    }
                }
            }
            Resume::Hold => {}
        }
        if self.gains != [1.0; 3] {
            self.high.tune(4000.0 / rate);
            self.low.tune(200.0 / rate);
        }
    }

    fn mix(&self, input: f64, high: f64, low: f64) -> f64 {
        let [treble, mid, bass] = self.gains;
        low * bass + (high - low) * mid + (input - high) * treble
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2]) -> [f64; 2] {
        if self.gains == [1.0; 3] {
            return input;
        }
        std::array::from_fn(|ch| {
            let high = self.high.split(input[ch], ch);
            let low = self.low.split(high, ch);
            let first = self.mix(input[ch], high, low);
            let high = self.high.finish(first, ch);
            let low = self.low.finish(high, ch);
            self.mix(first, high, low)
        })
    }
}

#[derive(Debug, Default)]
pub struct Equalizer {
    smooth: SmoothEq,
    bands: crush::Bank<4>,
    tuning: Option<([[f64; 3]; 4], f64)>,
    crush_idle: DampedIdle,
    blend: f64,
}

impl Equalizer {
    /// The H strips share three smooth gains, a crossfade, then four
    /// frequency, drive and crush triples in descending frequency order.
    pub fn prepare(&mut self, controls: [f64; 16], rate: f64, frames: usize, quiet: [usize; 2]) {
        let [
            high,
            mid,
            low,
            blend,
            treble_f,
            treble,
            treble_crush,
            high_mid_f,
            high_mid,
            high_mid_crush,
            low_mid_f,
            low_mid,
            low_mid_crush,
            bass_f,
            bass,
            bass_crush,
        ] = controls;
        self.tune(
            [high, mid, low],
            blend,
            [
                [treble_f, treble, treble_crush],
                [high_mid_f, high_mid, high_mid_crush],
                [low_mid_f, low_mid, low_mid_crush],
                [bass_f, bass, bass_crush],
            ],
            rate,
            frames,
            quiet,
        );
    }

    fn tune(
        &mut self,
        gains: [f64; 3],
        blend: f64,
        bands: [[f64; 3]; 4],
        rate: f64,
        frames: usize,
        quiet: [usize; 2],
    ) {
        self.smooth.tune(gains, rate, frames, quiet);
        match self.crush_idle.advance(blend > 0.0, frames, quiet) {
            Resume::Reset => {
                self.bands = crush::Bank::default();
                self.tuning = None;
            }
            Resume::Release(missed) => self.bands.release(missed),
            Resume::Hold => {}
        }
        self.blend = blend;
        if blend == 0.0 || self.tuning == Some((bands, rate)) {
            return;
        }
        let previous = self.tuning.replace((bands, rate));
        // Frequency law, span, offset in Hz and minimum normalized cutoff.
        let ranges = [
            (2.0, 16000.0, 1000.0, 0.0001),
            (3.0, 7000.0, 300.0, 0.0001),
            (3.0, 3000.0, 40.0, 0.00001),
            (4.0, 1000.0, 20.0, 0.00001),
        ];
        let tuning = |i: usize| {
            let [frequency, drive, crush] = bands[i];
            let (exponent, span, offset, minimum) = ranges[i];
            let cutoff = (frequency.powf(exponent) * span + offset) / rate;
            [cutoff.max(minimum), drive, crush]
        };
        // One automation lane can move a single band. Keep the usual
        // four-band design for a preset, rate change or linked edits.
        if let Some((old, hz)) = previous
            && hz == rate
            && old.iter().zip(bands).any(|(&a, b)| a == b)
        {
            for (i, band) in bands.iter().enumerate() {
                if old[i] != *band {
                    self.bands.tune_band(i, tuning(i));
                }
            }
        } else {
            self.bands.tune(std::array::from_fn(tuning));
        }
    }

    #[inline]
    pub fn process(&mut self, input: [f64; 2], dry: [f64; 2], dynamics: &Dynamics) -> [f64; 2] {
        let smooth = self.smooth.process(input);
        let crushed = if self.blend == 0.0 {
            [0.0; 2]
        } else {
            self.bands.process(input, dry)
        };
        std::array::from_fn(|ch| {
            dynamics.boost(smooth[ch]) * (1.0 - self.blend)
                + dynamics.boost(crushed[ch]) * self.blend
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_band_edits_match_rebuilding_every_resonator() {
        let mut cached = Equalizer::default();
        let mut reference = Equalizer::default();
        let dynamics = Dynamics::new(0.875, 0.35, 0.48, 0.1, 1.);
        let mut controls = [0.68; 16];
        for rate in [96_000., 44_100., 48_000.] {
            for i in 0..192 {
                controls[4 + i % 12] = ((i * 31) % 97) as f64 / 96.;
                controls[3] = if i % 19 == 0 { 0. } else { 0.85 };
                let input = [(i as f64 * 0.375).sin(), -0.25];
                reference.tuning = None;
                let run = |eq: &mut Equalizer| {
                    eq.prepare(controls, rate, 1, [0; 2]);
                    eq.process(input, input, &dynamics).map(f64::to_bits)
                };
                assert_eq!(run(&mut cached), run(&mut reference));
            }
        }
    }

    #[test]
    fn rapid_crush_retunes_do_not_poison_the_resonators() {
        let mut eq = Equalizer::default();
        let dynamics = Dynamics::new(1.0, 0.5, 0.5, 0.5, 1.0);
        for i in 0..1536 {
            let cutoff = f64::from(i % 2);
            eq.tune([1.0; 3], 1.0, [[cutoff, 1.0, 0.5]; 4], 44100.0, 1, [0; 2]);
            let input = if i == 0 { [1e-8, -1e-8] } else { [0.0; 2] };
            let output = eq.process(input, input, &dynamics);
            assert!(output.iter().all(|x| x.abs() < 0.0001), "sample {i}");
        }
    }

    #[test]
    fn one_dry_frame_preserves_the_crushed_return() {
        let mut eq = Equalizer::default();
        let dynamics = Dynamics::new(1.0, 0.5, 0.5, 0.5, 1.0);
        let mut process = |blend, input| {
            eq.tune([0.5; 3], blend, [[0.5; 3]; 4], 44100.0, 1, [0; 2]);
            eq.process(input, input, &dynamics)
        };
        let first = process(1.0, [1.0, 0.0]);
        assert_ne!(first[0], 0.0);
        assert_eq!(process(0.0, [0.0, 1.0]), [0.0, 1.0]);
        let resumed = process(1.0, [0.0; 2]);
        assert_ne!(resumed[0], 0.0);
        assert_eq!(resumed[1], 0.0);
    }

    #[test]
    fn short_crossfades_also_age_the_quantizer_hold() {
        let mut eq = Equalizer::default();
        let dynamics = Dynamics::new(1., 0.5, 0.5, 0.5, 1.);
        let mut silence = crate::stages::StereoSilence::default();
        let mut run = |frames, blend, input| {
            let quiet = silence.count_block([&[input; 1024][..frames], &[-input; 1024][..frames]]);
            let mut bands = [[0.5, 0., 0.5]; 4];
            bands[3] = [0., 1., 1.];
            eq.tune([0.5; 3], blend, bands, 44_100., frames, quiet);
            let mut peak = 0f64;
            for _ in 0..frames {
                let dry = [input, -input];
                for y in eq.process(dry, dry, &dynamics) {
                    assert!(y.is_finite());
                    peak = peak.max(y.abs());
                }
            }
            peak
        };
        run(1024, 1., 0.125);
        for _ in 0..64 {
            run(1024, 0., 0.);
            run(1, 1., 0.);
        }
        assert!(run(1024, 1., 0.) < 1e-5);
    }
}
