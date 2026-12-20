//! SampleUndelay · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel,
    delay::{Line, Tap},
};
use metadata::{compensation, milliseconds, samples};

airwindows_dsp::plugin!(stereo, airwindows_dsp::Dual<State>, metadata::METADATA);

fn delay_tap(params: &[f32; 4], rate: f64) -> Tap {
    // Host compensation subtracts 50 ms, giving the dial its negative range.
    let [coarse, fine, fraction, mix] = params.map(f64::from);
    let delayed = metadata::delay_frames(airwindows_dsp::delay::ALIGNMENT_HZ, milliseconds(coarse));
    let wet = f64::from((mix * 2.0 - 1.0) as f32);
    Tap::aligned(delayed + samples(fine), fraction, wet, rate).with_dry_delay(compensation(rate))
}

struct State(Line);

impl Default for State {
    fn default() -> Self {
        Self(Line::new(123456789))
    }
}

impl MonoKernel<4> for State {
    fn reset(&mut self) {
        self.0.reset(123456789);
    }

    fn render_mono(
        &mut self,
        _precision: airwindows_dsp::Precision,
        rate: f64,
        params: &[f32; 4],
        samples: &mut [f64],
    ) {
        let tap = delay_tap(params, rate);
        // The original AU dithers to float. Keep that dither in both host formats.
        for x in samples {
            *x = self
                .0
                .process_at(*x, &tap, rate, airwindows_dsp::Precision::Single);
        }
    }
}
