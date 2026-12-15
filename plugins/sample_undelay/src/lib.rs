//! SampleUndelay · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter,
    delay::{Line, Tap},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<airwindows_dsp::Dual<State>, _>(
    "SampleUndelay",
    "rssapu",
    &[
        Parameter::new("ms", 0.5).curve(milliseconds).unit("ms"),
        Parameter::new("Samples", 0.0)
            .curve(samples)
            .unit("samples"),
        Parameter::new("Subsample", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
)
.with_rate_dependent_latency(|rate| (0.05 * rate).floor() as u32, 2205);

// AU indexed controls round after both the normalized and physical
// values have passed through Float32. Text edits must use the same bins.
fn milliseconds(x: f64) -> f64 {
    let ms = (f64::from(x as f32) * 100.0 - 50.0) as f32;
    (f64::from(ms) + 0.5).floor()
}

fn samples(x: f64) -> f64 {
    let fine = (f64::from(x as f32) * 100.0) as f32;
    (f64::from(fine) + 0.5).floor()
}

fn delay_tap(params: &[f32; 4], rate: f64) -> Tap {
    // Host compensation subtracts 50 ms, giving the dial its negative range.
    let [coarse, fine, fraction, mix] = params.map(f64::from);
    let delayed = (50.0 + milliseconds(coarse)) * (44.1 * airwindows_dsp::math::scale(rate));
    let wet = f64::from((mix * 2.0 - 1.0) as f32);
    Tap::new(delayed + samples(fine), fraction, wet)
}

struct State(Line);

impl Default for State {
    fn default() -> Self {
        Self(Line::new(123456789))
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.0.reset(123456789);
    }

    fn render(
        &mut self,
        _precision: airwindows_dsp::Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        _right: &mut [f64],
    ) {
        let tap = delay_tap(params, rate);
        // This AU-only processor always uses its native output dither.
        for x in left {
            *x = self.0.process(*x, &tap, airwindows_dsp::Precision::Single);
        }
    }
}
