//! CStrip · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 12, 0b100000000000>, metadata::METADATA);

use airwindows_dsp::{
    Kernel, Precision,
    delay::Recording,
    gate::ZeroCrossing,
    math, noise,
    ramp::Crossfade,
    stages::{DampedIdle, Resume, StereoSilence},
    strip::{Alternation, Compression, Compressor, Cuts, Filters, Tone},
};

#[derive(Default)]
struct State {
    gate: [ZeroCrossing; 2],
    gate_idle: DampedIdle,
    silence: StereoSilence,
    after_gate: StereoSilence,
    filters: Filters,
    compressor: Compressor,
    gain_banks: Alternation,
    // 700 design samples at 192 kHz, plus interpolation support.
    lag: Recording<[f64; 2], 3056>,
    shift: Crossfade<f64>,
    bank: usize,
    noise: noise::Stereo,
}

impl Kernel<12> for State {
    fn reset(&mut self) {
        self.gate = Default::default();
        self.gate_idle = DampedIdle::default();
        self.silence = StereoSilence::default();
        self.after_gate = StereoSilence::default();
        self.filters = Default::default();
        self.compressor = Default::default();
        self.gain_banks = Alternation::default();
        self.lag.reset();
        self.shift = Crossfade::default();
        self.bank = 0;
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 12],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            treble,
            mid,
            bass,
            lowpass,
            high,
            low,
            highpass,
            gate,
            amount,
            speed,
            lag,
            output,
        ] = params;
        let tone = Tone::new(rate, [treble, mid, bass], high, low);
        let cuts = Cuts::new(rate, lowpass, highpass, output);
        let compression = Compression::new(rate, amount, speed);
        let threshold = f64::from(gate).powf(4.0) / 3.0 + 0.00018;
        let offset = metadata::shift(f64::from(lag));
        let scale = math::scale(rate);
        let gate_active = threshold > 0.00018;
        let (input_quiet, quiet) = if gate_active {
            (self.silence.count_block([left, right]), [0; 2])
        } else {
            self.silence
                .count_shared(&mut self.after_gate, [left, right])
        };
        match self.gate_idle.advance(gate_active, left.len(), input_quiet) {
            Resume::Reset => self.gate = Default::default(),
            Resume::Release(missed) => {
                for (gate, elapsed) in self.gate.iter_mut().zip(missed) {
                    gate.skip(elapsed);
                }
            }
            _ => {}
        }

        let mut elapsed = [0; 2];
        self.compressor.prepare(&compression, left.len(), quiet);
        self.gain_banks
            .prepare_gain(&mut self.compressor, &compression, self.bank, left.len());
        let channels = self
            .filters
            .prepare(&cuts, &tone, self.bank, left.len(), quiet);
        for (l, r) in left.iter_mut().zip(right) {
            let mut source = [*l, *r];
            self.bank ^= 1;
            let mut input = self.noise.input(*l, *r);
            if gate_active {
                for i in 0..2 {
                    input[i] = self.gate[i].process_strip(input[i], threshold);
                    if input[i] == 0. {
                        source[i] = 0.;
                    }
                }
                let quiet = self.after_gate.count_frame(source);
                for ch in 0..2 {
                    elapsed[ch] += quiet[ch];
                }
            }
            let frame = std::array::from_fn(|i| {
                let filters = &mut channels[i];
                let mut sample = input[i];
                // Saving the dry signal here would let the treble path
                // reintroduce it on the next frame with the gate shut.
                let reference = filters.eq.advance(sample);
                sample = filters.highpass(sample, self.bank, &cuts);
                if compression.active() {
                    sample =
                        self.compressor
                            .compress(i, source[i], sample, self.bank, &compression);
                }
                if tone.active() {
                    sample = filters.eq.process(sample, reference, self.bank, &tone);
                }
                sample
            });
            // Zero lag still records audio for future delay changes.
            self.lag.push(frame);
            let frame = self.shift.render(offset, rate, |age| {
                let i = age as usize;
                let a = self.lag.at_design(i, scale);
                if age.fract() == 0. {
                    return a;
                }
                math::mix(a, self.lag.at_design(i + 1, scale), age.fract())
            });
            let output = std::array::from_fn(|i| channels[i].lowpass(frame[i], self.bank, &cuts));
            [*l, *r] = self.noise.output(output, precision);
        }
        if elapsed != [0; 2] {
            self.filters.record_quiet(&cuts, &tone, elapsed);
            self.compressor.record_quiet(&compression, elapsed);
        }
    }
}

#[test]
fn a_closed_gate_releases_both_polarities_even_with_a_live_source() {
    for precision in [Precision::Single, Precision::Double] {
        let mut state = State::default();
        let mut block = |gate: f32, level: f64| {
            let mut left = [level; 1024];
            let mut right = [-level; 1024];
            let settings = [0.5, 0.5, 0.5, 1., 0.4, 0.4, 0., gate, 1., 1., 0., 0.5];
            state.render(precision, 44_100., &settings, &mut left, &mut right);
            [left[0], right[0], left[1], right[1]]
        };
        let fresh = block(0., 0.00125);
        for _ in 0..16 {
            block(0.5, 0.25);
        }
        // Noise below threshold still reaches the input of the gate.
        for _ in 0..48 {
            block(0.5, 0.001);
        }
        let after = block(0., 0.00125);
        for (sample, expected) in after.into_iter().zip(fresh) {
            assert!((sample - expected).abs() < 1e-7, "{sample} vs {expected}");
        }
    }
}

#[test]
fn a_closed_gate_cannot_feed_the_treble_history() {
    for precision in [Precision::Single, Precision::Double] {
        for first in [0.5, 1.] {
            let mut state = State::default();
            for treble in [first, 1.] {
                let mut l = [0.125];
                let mut r = [-0.125];
                let params = [treble, 0.5, 0.5, 1., 0.4, 0.4, 0., 1., 0., 0., 0., 0.5];
                state.render(precision, 44100., &params, &mut l, &mut r);
                assert!(l[0].abs() < 1e-7 && r[0].abs() < 1e-7);
            }
        }
    }
}

#[test]
fn a_closed_gate_releases_bypassed_eq_while_the_other_channel_stays_live() {
    for precision in [Precision::Single, Precision::Double] {
        let mut state = State::default();
        let mut render = |bass, gate, l: &mut [f64], r: &mut [f64]| {
            let params = [0.5, 0.5, bass, 1., 0.4, 0., 0., gate, 0., 0., 0., 0.5];
            state.render(precision, 44_100., &params, l, r);
        };
        for _ in 0..8 {
            render(1., 0., &mut [0.125; 1024], &mut [-0.5; 1024]);
        }
        for _ in 0..64 {
            render(0.5, 1., &mut [0.125; 1024], &mut [-0.5; 1024]);
            render(1., 1., &mut [0.125], &mut [-0.5]);
        }
        let mut l = [0.125; 64];
        let mut r = [-0.5; 64];
        render(1., 1., &mut l, &mut r);
        for (x, y) in l.into_iter().zip(r) {
            assert!(
                x.abs() < 1e-6 && (y - r[0]).abs() < 1e-6 && y < -0.5,
                "{x}, {y}"
            );
        }
    }
}
