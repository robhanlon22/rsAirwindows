//! SampleDelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
    delay::{Line, Tap},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

struct State {
    tap: Tap,
    left: Line,
    right: Line,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tap: Tap::default(),
            left: Line::new(123456789),
            right: Line::new(987654321),
        }
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.left.reset(123456789);
        self.right.reset(987654321);
    }

    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // Keep both controls fractional until the tap floors their sum.
        let [coarse, fine, fraction, mix] = params.map(f64::from);
        let samples = coarse * (4410. * airwindows_dsp::math::scale(rate)) + fine * 10.;
        self.tap.tune_native(samples, fraction, mix * 2.0 - 1.0);
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.process_at(*l, &self.tap, rate, precision);
            *r = self.right.process_at(*r, &self.tap, rate, precision);
        }
    }
}
