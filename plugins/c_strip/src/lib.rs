//! CStrip · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::{
    Kernel, Precision,
    delay::History,
    gate::ZeroCrossing,
    noise,
    stages::{DampedIdle, Resume, StereoSilence},
    strip::{Compression, Compressor, Cuts, Filters, Tone},
};

#[derive(Default)]
struct State {
    gate: [ZeroCrossing; 2],
    gate_idle: DampedIdle,
    silence: StereoSilence,
    filters: Filters,
    compressor: Compressor,
    lag: History<[f64; 2], 1024>,
    bank: usize,
    noise: noise::Stereo,
}

impl Kernel<12> for State {
    fn reset(&mut self) {
        self.gate = Default::default();
        self.gate_idle = DampedIdle::default();
        self.silence = StereoSilence::default();
        self.filters = Default::default();
        self.compressor = Default::default();
        self.lag.reset();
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
        let offset = f64::from(lag).powf(5.0) * 700.0;
        let gate_active = threshold > 0.00018;
        let quiet = self.silence.count_block([left, right]);
        match self.gate_idle.advance(gate_active, left.len(), quiet) {
            Resume::Reset => self.gate = Default::default(),
            Resume::Release(missed) => {
                for (gate, elapsed) in self.gate.iter_mut().zip(missed) {
                    gate.skip(elapsed);
                }
            }
            _ => {}
        }
        self.compressor
            .reset_if_expired(&compression, left.len(), quiet);
        let channels = self.filters.prepare(&cuts, &tone, left.len(), quiet);
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            self.bank ^= 1;
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                let filters = &mut channels[i];
                let mut sample = input[i];
                if gate_active {
                    sample = self.gate[i].process_strip(sample, threshold);
                }
                // A dry sample stored before the gate can reach the
                // treble enhancer on the next frame, even at full cut.
                let reference = filters.eq.advance(sample);
                let source = if sample == 0. { 0. } else { raw[i] };
                sample = filters.highpass(sample, self.bank, &cuts);
                if compression.active() {
                    sample = self
                        .compressor
                        .compress(i, source, sample, self.bank, &compression);
                }
                if tone.active() {
                    sample = filters.eq.process(sample, reference, self.bank, &tone);
                }
                sample
            });
            // Zero lag still records audio for future delay changes.
            let frame = self.lag.push_delayed(frame, offset);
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
