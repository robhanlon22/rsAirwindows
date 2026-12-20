//! PurestSquish · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::squish, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    // Keep the two- and three-frame bass banks on the same time grid.
    // Interpolate their gain, leaving the audio path at the host rate.
    clock: airwindows_dsp::linked::Sidechain<4>,
    noise: noise::Stereo,
}

#[derive(Debug)]
struct Channel {
    compressor: squish::Compressor,
    bass: [BassEstimate; 5],
    gains: [f64; 2],
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            compressor: Default::default(),
            bass: Default::default(),
            gains: [1.; 2],
        }
    }
}

// Each detector sees only every second or third frame. A one-frame
// control change must touch only the two detectors that actually run.
#[derive(Debug, Default)]
struct BassEstimate {
    low: f64,
    weight: f64,
}

impl BassEstimate {
    fn highpass(&mut self, input: f64, cutoff: f64, weight: f64) -> f64 {
        // Stretching the window can otherwise leave a previous bass
        // estimate driving gain reduction on silence. Each doubling of
        // a subsonic window keeps one eighth of the prior estimate.
        if weight < self.weight {
            self.low = noise::flush_tiny(self.low * (weight / self.weight).powi(3));
        }
        self.weight = weight;
        self.low = self.low * (1.0 - cutoff) + input * cutoff;
        input - self.low
    }
}

impl Channel {
    fn gain(&mut self, input: f64, threshold: f64, cutoff: f64, weight: f64) -> f64 {
        self.compressor.process(1., |bank| {
            let level = self.bass[bank].highpass(input, cutoff, weight).abs();
            let target = (level > threshold).then(|| (threshold / level).max(threshold));
            (level, target)
        })
    }
}

impl Kernel<4> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            channels: Default::default(),
            clock: airwindows_dsp::linked::Sidechain::prepared(c),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.clock.reset();
        self.channels = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[amount, bass, output, wet] = params;
        let threshold = squish::threshold(amount);
        let bass_amount = f64::from(bass).powf(4.0);
        let cutoff = 1. - (1. - bass_amount);
        // A coefficient of 1/2,048 at 44.1 kHz puts the two detector
        // corners at about 1.7 and 1.1 Hz. Keep higher settings intact.
        let (cutoff, weight) = if 1.0 - cutoff == 1.0 {
            (0., 0.)
        } else {
            (cutoff, (2048.0 * bass_amount).min(1.))
        };
        let (drive, makeup) = squish::makeup(threshold);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            if let Some((detector, [drive, threshold, cutoff, weight])) =
                self.clock
                    .input(dry, sample_rate, [drive, threshold, cutoff, weight])
            {
                for (channel, input) in self.channels.iter_mut().zip(detector) {
                    let gain = channel.gain(input * drive, threshold, cutoff, weight);
                    channel.gains = [channel.gains[1], gain];
                }
            }
            let frame = std::array::from_fn(|i| {
                let sample = dry[i] * drive;
                let gain = self.clock.interpolate(self.channels[i].gains);
                sample * gain * (makeup * 0.5) * f64::from(output)
            });
            [*l, *r] = self
                .noise
                .output(math::mix(dry, frame, f64::from(wet)), precision);
        }
    }
}

#[test]
fn one_frame_at_zero_preserves_the_other_three_bass_estimates() {
    let mut state = State::default();
    state.render(
        Precision::Double,
        44_100.,
        &[1.; 4],
        &mut [0.25; 6],
        &mut [0.; 6],
    );
    let before = state.channels[0].bass.each_ref().map(|b| b.low);
    assert!(before.iter().all(|x| *x > 1.0));
    state.render(
        Precision::Double,
        44_100.,
        &[1., 0., 1., 1.],
        &mut [0.],
        &mut [0.],
    );
    let after = state.channels[0].bass.each_ref().map(|b| b.low);
    assert_eq!(after, [0., before[1], before[2], 0., before[4]]);
}
#[test]
fn bass_automation_preserves_the_twenty_hertz_response() {
    let mut state = State::default();
    let mut energy = 0.;
    for i in 1..=44_100 {
        let bass = if i % 2 == 1 { 0.29 } else { 0.30 };
        let mut left = [0.25 * (std::f64::consts::TAU * 20. * f64::from(i) / 44_100.).sin()];
        let mut right = left;
        state.render(
            Precision::Double,
            44_100.,
            &[0.5, bass, 1., 1.],
            &mut left,
            &mut right,
        );
        if i > 22_050 {
            energy += left[0] * left[0];
        }
    }
    let rms = (energy / 22_050.).sqrt();
    assert!((rms - 0.308_040_369_3).abs() < 1e-8, "20 Hz RMS {rms}");
}

#[test]
fn lowering_bass_bloom_does_not_hold_the_detector_open() {
    let mut state = State::default();
    for bass in [0., 0.01, 0.067, 0.1] {
        state.reset();
        // At 44.1 kHz and maximum BassBlm the high-pass output
        // is exactly zero as all five low-pass histories fill.
        state.render(
            Precision::Double,
            44_100.,
            &[1.; 4],
            &mut [0.25; 6],
            &mut [0.; 6],
        );
        for _ in 0..64 {
            state.render(
                Precision::Double,
                44_100.,
                &[1., bass, 1., 1.],
                &mut [0.; 1024],
                &mut [0.; 1024],
            );
        }
        let mut left = [0.01];
        let mut right = left;
        state.render(Precision::Double, 44_100., &[1.; 4], &mut left, &mut right);
        assert!(right[0] > 0.16);
        assert_eq!(left, right, "BassBlm {bass}");
    }
}
