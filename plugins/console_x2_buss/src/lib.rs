//! ConsoleX2Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{buss, curve, x2},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::console::LinkedStrip<State, 11, { u64::MAX }, { 1 << 8 }>, metadata::METADATA; editor = airwindows_editor::EDITOR);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    noise: noise::Stereo,
    silence: airwindows_dsp::stages::StereoSilence,
    eq: x2::Equalizer,
    compressor: buss::Compressor,
    output: buss::Output,
}

impl Kernel<11> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 11],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process(precision, sample_rate, params, left, right, false);
    }

    const GROUP_TICKS: bool = true;

    fn render_ticks(
        &mut self,
        rate: f64,
        params: &[f32; 11],
        left: &mut [f64],
        right: &mut [f64],
        changed: bool,
    ) {
        self.process(Precision::Double, rate, params, left, right, changed);
    }
}

impl State {
    #[inline]
    fn process(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 11],
        left: &mut [f64],
        right: &mut [f64],
        changed: bool,
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [eq @ .., threshold, pan, fader] = params.map(f64::from);
        let (quiet, linked_quiet) = self.silence.count_linked([left, right]);
        self.eq.prepare(eq, sample_rate, left.len(), quiet);
        let scale = math::scale(sample_rate);
        self.compressor
            .prepare(threshold, scale, left.len(), linked_quiet);
        self.output.prepare(pan, fader, scale);

        for (l, r, ramp) in span.frames(left, right) {
            // The original first design tick commits a changed target.
            // Every later tick in this run sees the same endpoint.
            let ramp = if changed { ramp::Ramp::END } else { ramp };
            let input = self.noise.high_gain_input(*l, *r);
            let decoded = input.map(curve::power_decode);
            let equalized = self.eq.process(decoded);
            let compressed = self.compressor.process(equalized);
            let output = self.output.process(compressed, ramp);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn skipped_windows_cannot_mute_the_opposite_channel() {
    let mut on = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
    on[8] = 0.25;
    airwindows_validation::checks::assert_linked_recovery::<State, _>(on, 8, 0.75);
}

#[test]
fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
    airwindows_validation::checks::assert_rate_return::<State, _>(std::array::from_fn(|i| {
        DESCRIPTOR.params[i].default
    }));
}
