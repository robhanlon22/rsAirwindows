//! ConsoleHChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{h, strip::Pan, x2},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::console::LinkedStrip<State, 26, { (1 << 26) - 2 }, { 1 << 18 }>, metadata::METADATA; editor = airwindows_editor::EDITOR);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    noise: noise::Stereo,
    silence: airwindows_dsp::stages::StereoSilence,
    tape: x2::Tape,
    eq: h::Equalizer,
    detector: x2::Detector,
    pan: Pan,
    output: x2::Output,
}

impl Kernel<26> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn reset(&mut self) {
        self.noise = Default::default();
        self.tape.reset();
        self.silence = Default::default();
        self.eq = Default::default();
        self.detector = Default::default();
        self.pan = Default::default();
        self.output = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 26],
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
        runs: &[airwindows_dsp::TickRun<26>],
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
        params: &[f32; 26],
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
        params: &[f32; 26],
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
        let quiet = self.silence.count_block([left, right]);
        let tape = x2::TapeSettings::new(trim, more, scale);
        self.eq.prepare(eq, sample_rate, left.len(), quiet);
        let dynamics = x2::Dynamics::new(threshold, attack, release, gate, scale);
        self.output.prepare(lowpass, highpass, fader, scale);
        self.pan.set(pan);
        self.output.strip(
            span.frames(left, right),
            pass,
            &mut self.noise,
            Some(&mut self.pan),
            |guarded, dry| {
                let input = self.tape.process(guarded, &tape);
                let frame = self.eq.process(input, dry, &dynamics);
                dynamics.observe_stereo(input, false);
                // ConsoleH keeps the detector running on the tape signal even at bypass.
                let peak = input[0].abs().max(input[1].abs());
                let gain = self.detector.gain(peak, &dynamics);
                frame.map(|x| x * gain)
            },
        );
    }
}

#[test]
fn rate_changes_let_an_impulse_die_away() {
    use airwindows_validation::checks::assert_rate_decay;
    let mut controls = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
    controls[2..5].copy_from_slice(&[0., 1., 0.]);
    // Excite the 4 kHz and 200 Hz crossovers separately.
    for (low, high) in [(2, 11), (50, 211)] {
        assert_rate_decay::<State, _>(&controls, [(44_100, low), (192_000, high)], 1e-6);
    }
}

#[test]
fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
    let mut controls = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
    controls[..2].fill(0.5);
    airwindows_validation::checks::assert_rate_return::<State, _>(controls);
}
