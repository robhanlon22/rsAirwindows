//! ConsoleHBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{buss, curve, h},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::console::LinkedStrip<State, 8, { u64::MAX }, { 1 << 3 }>, metadata::METADATA; editor = airwindows_editor::EDITOR);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    noise: noise::Stereo,
    silence: airwindows_dsp::stages::StereoSilence,
    cuts: buss::Cuts,
    eq: h::SmoothEq,
    compressor: buss::Compressor,
    output: buss::Output,
}

impl Kernel<8> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process(precision, sample_rate, params, left, right, false);
    }

    const GROUP_TICKS: bool = true;

    fn render_ticks(
        &mut self,
        rate: f64,
        params: &[f32; 8],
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
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
        changed: bool,
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [high, mid, low, threshold, lowpass, highpass, pan, fader] = params.map(f64::from);
        if changed || (left.len() == 1 && span.partial_end().is_none()) {
            self.cuts.tune_h_edit(highpass, lowpass, sample_rate);
        } else {
            self.cuts.tune_h(highpass, lowpass, sample_rate);
        }
        let (quiet, linked_quiet) = self.silence.count_linked([left, right]);
        self.eq
            .tune([high, mid, low], sample_rate, left.len(), quiet);
        let scale = math::scale(sample_rate);
        self.compressor
            .prepare(threshold, scale, left.len(), linked_quiet);
        self.output.prepare(pan, fader, scale);

        for (l, r, ramp) in span.frames(left, right) {
            // The original first design tick commits a changed target.
            // Every later tick in this run sees the same endpoint.
            let ramp = if changed { ramp::Ramp::END } else { ramp };
            let input = self.noise.high_gain_input(*l, *r);
            let filtered = self.cuts.process_h(buss::Stage::Input, input, ramp);
            let decoded = filtered.map(curve::power_decode);
            let filtered = self.cuts.process_h(buss::Stage::Middle, decoded, ramp);
            let equalized = self.eq.process(filtered);
            let compressed = self.compressor.process(equalized);
            let filtered = self.cuts.process_h(buss::Stage::Output, compressed, ramp);
            let output = self.output.process(filtered, ramp);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DESCRIPTOR, State};

    #[test]
    fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
        airwindows_validation::checks::assert_rate_return::<State, _>(std::array::from_fn(|i| {
            DESCRIPTOR.params[i].default
        }));
    }

    #[test]
    fn skipped_windows_cannot_mute_the_opposite_channel() {
        let mut on = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
        on[3] = 0.25;
        airwindows_validation::checks::assert_linked_recovery::<State, _>(on, 3, 0.75);
    }

    #[test]
    fn rate_changes_let_an_impulse_die_away() {
        use airwindows_validation::checks::assert_rate_decay;
        let mut controls = std::array::from_fn(|i| DESCRIPTOR.params[i].default);
        controls[0..3].copy_from_slice(&[0., 1., 0.]);
        // Excite the 4 kHz and 200 Hz crossovers separately.
        for (low, high) in [(2, 11), (50, 211)] {
            assert_rate_decay::<State, _>(&controls, [(44_100, low), (192_000, high)], 1e-6);
        }
    }

    #[test]
    fn alternating_active_cuts_keep_the_buss_finite() {
        let mut effect = (DESCRIPTOR.create)();
        for i in 0..1536 {
            let cutoff = if i % 2 == 0 { 0.01 } else { 0.99 };
            let params = [1.0, 1.0, 1.0, 1.0, cutoff, cutoff, 0.5, 0.5];
            let mut left = [0.0];
            let mut right = [0.0];
            effect.process(44100.0, &params, &mut left, &mut right);
            assert!(left[0].is_finite() && right[0].is_finite(), "sample {i}");
        }
    }
}
