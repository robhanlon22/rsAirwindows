//! ConsoleXChannel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{curve, x},
    ramp,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::console::Strip<State, 37, { (1 << 37) - 1 }>, metadata::METADATA; editor = airwindows_editor::EDITOR);

#[derive(Debug, Default)]
struct State(x::Strip, usize);

impl Kernel<37> for State {
    const GROUP_TICKS: bool = true;

    fn set_block_tail(&mut self, frames: usize) {
        self.1 = frames;
    }

    fn render_ticks(
        &mut self,
        rate: f64,
        params: &[f32; 37],
        left: &mut [f64],
        right: &mut [f64],
        changed: bool,
    ) {
        if changed && left.len() > 1 {
            self.0.render_edit(rate, params, left, right, |frame| {
                frame.map(curve::scaled_encode)
            });
        } else {
            self.render(Precision::Double, rate, params, left, right);
        }
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 37],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.1, left.len());
        let block = self.0.prepare(sample_rate, params);
        for (l, r, ramp) in span.frames(left, right) {
            let frame = self.0.process([*l, *r], ramp, &block);
            [*l, *r] = self.0.output(frame.map(curve::scaled_encode), precision);
        }
    }
}

#[test]
fn the_filter_settles_after_the_fader_closes() {
    airwindows_validation::checks::assert_console_x_fade::<State>();
}
