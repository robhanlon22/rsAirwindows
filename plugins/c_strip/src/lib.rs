//! CStrip · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        State,
        12,
        0b100110110111,
        // A closed strip still receives the noise floor. Restore the
        // detector on the first attack below -54 dBFS and join the
        // ordinary glide continuously over the next six decibels.
        airwindows_dsp::ramp::AfterQuiet<0b110000000, 0b100110000000, false, 64>,
    >,
    metadata::METADATA
);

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
    core: airwindows_dsp::resample::Tapered<Signal, 12, 3, 44100, true, Signal>,
}

impl Kernel<12> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            gate: Default::default(),
            gate_idle: Default::default(),
            silence: Default::default(),
            core: airwindows_dsp::Kernel::prepared(c),
        }
    }
    fn reset(&mut self) {
        self.gate = Default::default();
        self.gate_idle = DampedIdle::default();
        self.silence = StereoSilence::default();
        self.core.reset();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 12],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // The detector and the dry split must see the *same* gate.
        // Filtering a short attack before measuring it can close the gate.
        let threshold = f64::from(params[7]).powf(4.0) / 3.0 + 0.00018;
        let scale = math::scale(rate);
        let active = threshold > 0.00018;
        let quiet = self.silence.count_block([left, right]);
        match self.gate_idle.advance(active, left.len(), quiet) {
            Resume::Reset => self.gate = Default::default(),
            Resume::Release(missed) => {
                for (gate, elapsed) in self.gate.iter_mut().zip(missed) {
                    gate.skip_at(elapsed, scale);
                }
            }
            _ => {}
        }
        if active {
            for (ch, input) in [&mut *left, &mut *right].into_iter().enumerate() {
                for x in input {
                    *x = self.gate[ch].process_strip_at(*x, threshold, scale);
                }
            }
        }
        self.core.render(precision, rate, params, left, right);
    }
}

#[derive(Default)]
struct Signal {
    silence: StereoSilence,
    filters: Filters,
    compressor: Compressor,
    gain_banks: Alternation,
    // 700 frames of time shift and the interpolation endpoint.
    lag: Recording<[f64; 2], 702>,
    shift: Crossfade<f64>,
    bank: usize,
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<12> for Signal {
    fn bypass_distance(params: &[f32; 12]) -> f64 {
        f64::from(params[10])
    }
    fn direct(input: [f64; 2], params: &[f32; 12]) -> [f64; 2] {
        let gain = 10f64.powf((f64::from(params[11]) * 36. - 18.) / 20.);
        input.map(|v| v * gain)
    }
}

impl Kernel<12> for Signal {
    fn reset(&mut self) {
        self.silence = StereoSilence::default();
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
        let offset = metadata::shift(f64::from(lag));
        let quiet = self.silence.count_block([left, right]);
        self.compressor.prepare(&compression, left.len(), quiet);
        self.gain_banks
            .prepare_gain(&mut self.compressor, &compression, self.bank, left.len());
        let channels = self
            .filters
            .prepare(&cuts, &tone, self.bank, left.len(), quiet);
        for (l, r) in left.iter_mut().zip(right) {
            let source = [*l, *r];
            self.bank ^= 1;
            // The gate can deliberately close to exact zero. Injecting
            // denormal protection *after* that decision would excite
            // the treble bands even while the input is muted.
            let input = if gate == 0. {
                self.noise.high_gain_input(*l, *r)
            } else {
                source
            };
            let frame = std::array::from_fn(|i| {
                let filters = &mut channels[i];
                let mut sample = input[i];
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
                let a = self.lag.at(i);
                if age.fract() == 0. {
                    return a;
                }
                math::mix(a, self.lag.at(i + 1), age.fract())
            });
            let output = std::array::from_fn(|i| channels[i].lowpass(frame[i], self.bank, &cuts));
            [*l, *r] = self.noise.output(output, precision);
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
