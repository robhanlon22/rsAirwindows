//! SampleUndelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel,
    delay::{Line, Tap},
};
use metadata::{compensation, milliseconds};

airwindows_dsp::plugin!(stereo, airwindows_dsp::Dual<State>, metadata::METADATA);

struct State {
    line: Line,
    tap: Tap,
}

impl Default for State {
    fn default() -> Self {
        Self {
            line: Line::new(123456789),
            tap: Tap::default(),
        }
    }
}

impl MonoKernel<4> for State {
    fn reset(&mut self) {
        self.line.reset(123456789);
    }

    fn render_mono(
        &mut self,
        _precision: airwindows_dsp::Precision,
        rate: f64,
        params: &[f32; 4],
        samples: &mut [f64],
    ) {
        // Host compensation subtracts 50 ms, giving the dial its negative range.
        let [coarse, fine, fraction, mix] = params.map(f64::from);
        let delayed =
            metadata::delay_frames(airwindows_dsp::delay::ALIGNMENT_HZ, milliseconds(coarse));
        let wet = f64::from((mix * 2.0 - 1.0) as f32);
        self.tap.tune(
            delayed + metadata::samples(fine),
            fraction,
            wet,
            rate,
            compensation(rate),
        );
        // The original AU dithers to float. Keep that dither in both host formats.
        for x in samples {
            *x = self
                .line
                .process_at(*x, &self.tap, rate, airwindows_dsp::Precision::Single);
        }
    }
}
