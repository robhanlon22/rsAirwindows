//! PurestFade · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, purest};
use metadata::GAIN;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State(purest::Gain);

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, fade] = params.map(f64::from);
        let db = GAIN.plain(gain);
        let speed = 44_100. * 0.004 / fade.max(0.0027);
        self.0
            .apply_at(precision, [db, fade], rate, speed, left, right);
    }
}
