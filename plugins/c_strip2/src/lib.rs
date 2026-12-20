//! CStrip2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Tapered<State, 10, 5, 44100, true, State>,
        10,
        0b1011011111,
        airwindows_dsp::ramp::AfterQuiet<0b11000000, 0b1011000000>,
    >,
    metadata::METADATA
);

use airwindows_dsp::{
    capacitor::Bank,
    stages::{DampedIdle, Resume, StereoSilence},
    strip::{Alternation, Compression, Compressor, Equalizer, Tone},
};

#[derive(Default)]
struct State {
    filters: Bank,
    cutoff: airwindows_dsp::ramp::Switched<2>,
    silence: StereoSilence,
    after_filters: StereoSilence,
    filters_idle: DampedIdle,
    eq_idle: DampedIdle,
    compressor: Compressor,
    eq: [Equalizer; 2],
    eq_banks: Alternation,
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

impl airwindows_dsp::resample::Direct<10> for State {
    fn direct(input: [f64; 2], params: &[f32; 10]) -> [f64; 2] {
        // The high cut subtracts three low passes before the drive.
        let hp = (1. - f64::from(params[6]).powi(2)).powi(3);
        input.map(|x| drive_output(x * hp, 3. * f64::from(params[9])))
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
        let mix =
            airwindows_dsp::ramp::engagement((1. - f64::from(low_cap)).max(f64::from(high_cap)));
        let filtering = mix > 0.;
        let tracking = filtering || self.cutoff.audible();
        let (input_quiet, quiet) = if tracking {
            (self.silence.count_block([left, right]), [0; 2])
        } else {
            self.silence
                .count_shared(&mut self.after_filters, [left, right])
        };
        match self
            .filters_idle
            .advance(filtering, left.len(), input_quiet)
        {
            Resume::Release(missed) => self.filters.release(missed),
            Resume::Reset => self.filters = Bank::default(),
            _ => {}
        }

        let mut elapsed = [0; 2];
        match self.eq_idle.advance(tone.active(), left.len(), quiet) {
            Resume::Release(missed) => {
                for (eq, frames) in self.eq.iter_mut().zip(missed) {
                    eq.release(frames);
                }
            }
            Resume::Reset => self.eq = Default::default(),
            _ => {}
        }
        self.compressor.prepare(&compression, left.len(), quiet);
        self.eq_banks
            .prepare_eq(&mut self.eq, &tone, &compression, self.bank, left.len());
        for (l, r) in left.iter_mut().zip(right) {
            let mut source = [*l, *r];
            let mut frame = self.noise.high_gain_input(*l, *r);
            if let Some(([low, high], wet)) = self.cutoff.engage([lp, hp], mix, rate) {
                let filtered = self.filters.process_at(frame, [low; 2], [high; 2], rate);
                frame = airwindows_dsp::math::mix(frame, filtered, wet);
                // An exact filter null silences a live source. A ringing
                // filter can also outlast it. Within the guard noise range
                // use the original input to preserve genuinely quiet audio.
                let guard = 2. * noise::high_gain_denormal(0., u32::MAX);
                for ch in 0..2 {
                    if frame[ch] == 0. || frame[ch].abs() > guard {
                        source[ch] = frame[ch];
                    }
                }
            }
            if tracking {
                let quiet = self.after_filters.count_frame(source);
                for ch in 0..2 {
                    elapsed[ch] += quiet[ch];
                }
            }
            // In CStrip2 the compressor alone clocks the two-way bank.
            if compression.active() {
                self.bank ^= 1;
                frame = std::array::from_fn(|i| {
                    self.compressor
                        .compress(i, source[i], frame[i], self.bank, &compression)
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
        if elapsed != [0; 2] {
            if !tone.active() {
                self.eq_idle.record_quiet(elapsed);
            }
            self.compressor.record_quiet(&compression, elapsed);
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

#[test]
fn closed_highpass_cannot_reintroduce_old_bass_during_eq_automation() {
    for precision in [Precision::Single, Precision::Double] {
        let mut state = State::default();
        let mut render = |bass, high_cap, frames| {
            let params = [0.5, 0.5, bass, 0.5, 0., 1., high_cap, 0., 0., 0.33];
            let mut l = [0.125; 1024];
            let mut r = [-0.125; 1024];
            state.render(
                precision,
                44_100.,
                &params,
                &mut l[..frames],
                &mut r[..frames],
            );
            [l[0], r[0]]
        };
        for _ in 0..8 {
            render(1., 0., 1024);
        }
        for _ in 0..64 {
            render(0.5, 1., 1024);
            render(1., 1., 1);
        }
        for sample in render(1., 1., 1024) {
            assert!(sample.abs() < 1e-6, "{sample}");
        }
    }
}
