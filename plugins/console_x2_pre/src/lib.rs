//! ConsoleX2Pre · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::x2, math, noise, ramp};

airwindows_dsp::plugin!(stereo, airwindows_dsp::console::LinkedStrip<State, 17, { (1 << 17) - 2 }, { 1 << 10 },airwindows_dsp::console::Preamp>, metadata::METADATA; editor = airwindows_editor::EDITOR);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    noise: noise::Stereo,
    silence: airwindows_dsp::stages::StereoSilence,
    tape: x2::Tape,
    eq: x2::Equalizer,
    detectors: [x2::Detector; 2],
    output: x2::Output,
}

impl Kernel<17> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn reset(&mut self) {
        self.noise = noise::Stereo::default();
        self.tape.reset();
        self.silence = Default::default();
        self.eq = x2::Equalizer::default();
        self.detectors = Default::default();
        self.output = x2::Output::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 17],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process(
            x2::Render::new(precision, false),
            sample_rate,
            params,
            left,
            right,
        );
    }

    const GROUP_TICKS: bool = true;

    const GROUP_RUNS: bool = true;

    fn render_runs(
        &mut self,
        rate: f64,
        runs: &[airwindows_dsp::TickRun<17>],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let batch = x2::Batch::collect(runs, left, right, |pass, p, l, r| {
            self.process(pass, rate, p, l, r);
        });
        if let Some(batch) = batch {
            self.output.finish_batch::<false>(&batch, left, right);
        }
    }

    fn render_ticks(
        &mut self,
        rate: f64,
        params: &[f32; 17],
        left: &mut [f64],
        right: &mut [f64],
        changed: bool,
    ) {
        self.process(
            x2::Render::new(Precision::Double, changed),
            rate,
            params,
            left,
            right,
        );
    }
}

impl State {
    #[inline]
    fn process(
        &mut self,
        pass: x2::Render<'_>,
        sample_rate: f64,
        params: &[f32; 17],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [
            trim,
            more,
            eq @ ..,
            threshold,
            attack,
            release,
            gate,
            lowpass,
            highpass,
            fader,
        ] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let quiet = self.silence.count_block([left, right]);
        let tape = x2::TapeSettings::new(trim, more, scale);
        self.eq.prepare(eq, sample_rate, left.len(), quiet);
        let dynamics = x2::Dynamics::new(threshold, attack, release, gate, scale);
        self.output.prepare(lowpass, highpass, fader, scale);

        self.output.strip(
            span.frames(left, right),
            pass,
            &mut self.noise,
            None,
            |guarded, _| {
                let input = self.tape.process(guarded, &tape);
                let mut frame = self.eq.process(input);
                dynamics.observe_stereo(frame, false);

                // Pre keeps both independent detectors running on bypass.
                for (sample, detector) in frame.iter_mut().zip(&mut self.detectors) {
                    let gain = detector.gain(sample.abs(), &dynamics);
                    if dynamics.enabled() {
                        *sample = dynamics.boost(*sample) * gain;
                    }
                }

                frame
            },
        );
    }
}

#[test]
fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
    let mut controls = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
    controls[..2].fill(0.5);
    airwindows_validation::checks::assert_rate_return::<State, _>(controls);
}
