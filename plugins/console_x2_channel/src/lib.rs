//! ConsoleX2Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{strip::Pan, x2},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::console::LinkedStrip<State, 18, { (1 << 18) - 2 }, { 1 << 10 }>, metadata::METADATA; editor = airwindows_editor::EDITOR);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    noise: noise::Stereo,
    silence: airwindows_dsp::stages::StereoSilence,
    tape: x2::Tape,
    eq: x2::Equalizer,
    detector: x2::Detector,
    idle: airwindows_dsp::stages::Idle,
    pan: Pan,
    output: x2::Output,
}

impl Kernel<18> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn reset(&mut self) {
        self.noise = noise::Stereo::default();
        self.tape.reset();
        self.silence = Default::default();
        self.eq = x2::Equalizer::default();
        self.detector = x2::Detector::default();
        self.idle = Default::default();
        self.pan = Pan::default();
        self.output = x2::Output::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 18],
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
        runs: &[airwindows_dsp::TickRun<18>],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let batch = x2::Batch::collect(runs, left, right, |pass, p, l, r| {
            self.process(pass, rate, p, l, r);
        });
        if let Some(batch) = batch {
            self.output.finish_batch::<true>(&batch, left, right);
        }
    }

    fn render_ticks(
        &mut self,
        rate: f64,
        params: &[f32; 18],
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
        params: &[f32; 18],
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
            pan,
            fader,
        ] = params.map(f64::from);
        let scale = math::scale(sample_rate);
        let (quiet, linked_quiet) = self.silence.count_linked([left, right]);
        let tape = x2::TapeSettings::new(trim, more, scale);
        self.eq.prepare(eq, sample_rate, left.len(), quiet);
        let dynamics = x2::Dynamics::new(threshold, attack, release, gate, scale);
        // On a short bypass discard the partial sum but keep the
        // phase, gate and completed detector windows.
        let enabled = dynamics.enabled();
        if self.idle.expired_on_resume(enabled, left.len()) || (!enabled && linked_quiet) {
            self.detector = Default::default();
        } else if !enabled {
            self.detector.clear_sum();
        }
        self.output.prepare(lowpass, highpass, fader, scale);
        self.pan.set(pan);

        self.output.strip(
            span.frames(left, right),
            pass,
            &mut self.noise,
            Some(&mut self.pan),
            |guarded, _| {
                let input = self.tape.process(guarded, &tape);
                let mut frame = self.eq.process(input);
                dynamics.observe_stereo(frame, !enabled);

                // Channel links the detector and pauses its clock on bypass.
                if enabled {
                    let peak = frame[0].abs().max(frame[1].abs());
                    let gain = self.detector.gain(peak, &dynamics);
                    frame = frame.map(|x| dynamics.boost(x) * gain);
                }

                frame
            },
        );
    }
}

#[test]
fn skipped_windows_cannot_mute_the_opposite_channel() {
    let mut on = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
    on[10] = 0.25;
    on[11] = 0.875;
    airwindows_validation::checks::assert_linked_recovery::<State, _>(on, 10, 0.25);
}

#[test]
fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
    let mut controls = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
    controls[..2].fill(0.5);
    airwindows_validation::checks::assert_rate_return::<State, _>(controls);
}
