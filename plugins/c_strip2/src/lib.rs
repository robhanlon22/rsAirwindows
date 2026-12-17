//! CStrip2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::{
    capacitor::Bank,
    stages::{DampedIdle, Resume, StereoSilence},
    strip::{Compression, Compressor, Equalizer, Tone},
};

#[derive(Default)]
struct State {
    filters: Bank,
    silence: StereoSilence,
    filters_idle: DampedIdle,
    eq_idle: DampedIdle,
    compressor: Compressor,
    eq: [Equalizer; 2],
    bank: usize,
    noise: noise::Stereo,
}

fn drive_output(input: f64, gain: f64) -> f64 {
    if gain == 1.0 {
        return input;
    }
    let raw = input * gain;
    let limited = raw.clamp(-1.0, 1.0);
    let x = limited * 1.2533141373155;
    let saturated = (x * x.abs()).sin() / if x == 0.0 { 1.0 } else { x.abs() };
    if gain < 2.0 {
        let mix = (gain - 1.0).max(0.0);
        raw * (1.0 - mix) + saturated * mix
    } else if gain > 2.0 {
        let mix = gain - 2.0;
        saturated * (1.0 - mix) + (limited * clip::SINE_LIMIT).sin() * mix
    } else {
        saturated
    }
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            treble,
            mid,
            bass,
            high,
            low,
            low_cap,
            high_cap,
            amount,
            speed,
            output,
        ] = params;
        let tone = Tone::new(rate, [treble, mid, bass], high, low);
        let compression = Compression::new(rate, amount, speed);
        let lp = f64::from(low_cap).powf(2.0);
        let hp = f64::from(high_cap).powf(2.0);
        let gain = f64::from(output) * 3.0;
        let filtering = lp < 1. || hp > 0.;
        let quiet = self.silence.count_block([left, right]);
        match self.filters_idle.advance(filtering, left.len(), quiet) {
            Resume::Release(missed) => self.filters.release(missed),
            Resume::Reset => self.filters = Bank::default(),
            _ => {}
        }
        match self.eq_idle.advance(tone.active(), left.len(), quiet) {
            Resume::Release(missed) => {
                for (eq, frames) in self.eq.iter_mut().zip(missed) {
                    eq.release(frames);
                }
            }
            Resume::Reset => self.eq = Default::default(),
            _ => {}
        }
        if self
            .compressor
            .reset_if_expired(&compression, left.len(), quiet)
        {
            for channel in &mut self.eq {
                channel.resume_alternation(self.bank);
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            let mut frame = self.noise.input(*l, *r);
            if filtering {
                frame = self.filters.process(frame, [lp; 2], [hp; 2]);
            }
            // In CStrip2 the compressor alone clocks the two-way bank.
            if compression.active() {
                self.bank ^= 1;
                frame = std::array::from_fn(|i| {
                    self.compressor
                        .compress(i, raw[i], frame[i], self.bank, &compression)
                });
            }
            if tone.active() {
                frame = std::array::from_fn(|i| {
                    let reference = self.eq[i].advance(frame[i]);
                    self.eq[i].process(frame[i], reference, self.bank, &tone)
                });
            }
            [*l, *r] = self
                .noise
                .output(frame.map(|x| drive_output(x, gain)), precision);
        }
    }
}

#[test]
fn releasing_the_detector_does_not_raise_a_slow_capacitor_tail() {
    for precision in [Precision::Single, Precision::Double] {
        let mut state = State::default();
        let mut block = |level: f64| {
            let mut left = [level; 1024];
            let mut right = [-level; 1024];
            let settings = [0.5, 0.5, 0.5, 0.5, 0.5, 0.01, 0., 1., 1., 0.33];
            state.render(precision, 44_100., &settings, &mut left, &mut right);
            left.into_iter().chain(right).fold(0f64, |peak, x| {
                assert!(x.is_finite());
                peak.max(x.abs())
            })
        };
        for _ in 0..128 {
            block(0.25);
        }
        // LowCap is still feeding the detector after the input stops.
        for _ in 0..8 {
            let peak = block(0.);
            assert!((1e-5..1e-4).contains(&peak), "tail peak {peak}");
        }
    }
}
