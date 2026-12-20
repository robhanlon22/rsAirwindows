//! Mastering2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
    mastering::{Settings, Stereo},
    math,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    side: SidePass,
    stereo: Stereo,
}

impl Kernel<7> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            side: Default::default(),
            stereo: Stereo::prepared(c),
        }
    }
    fn reset(&mut self) {
        self.side = Default::default();
        self.stereo.reset();
    }

    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 7],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [sidepass, controls @ ..] = *params;
        let settings =
            Settings::new(sample_rate, controls, MODES, precision).with_sidepass(sidepass);
        self.stereo
            .process_block(left, right, &settings, |frame, amount| {
                self.side.filter(frame, amount)
            });
    }
}

/// Alternate two first-stage low passes, then remove their smoothed bass from the side.
#[derive(Debug, Default)]
struct SidePass {
    first: [f64; 2],
    second: f64,
    next: usize,
}

impl SidePass {
    fn filter(&mut self, [left, right]: [f64; 2], amount: f64) -> [f64; 2] {
        let mid = left + right;
        let side = left - right;
        let first = &mut self.first[self.next];
        *first = math::one_pole(*first, side, amount);
        self.next ^= 1;
        self.second = math::one_pole(self.second, *first, amount);
        let filtered = side - self.second.sin();
        [(mid + filtered) / 2.0, (mid - filtered) / 2.0]
    }
}
