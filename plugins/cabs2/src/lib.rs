//! Cabs2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, filters::angle, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<State, 2, State, 44100>,
        2,
    >,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    cuts: angle::StereoCuts,
    noise: noise::Stereo,
}

// Continue the instantaneous part of the speaker response above the
// original Nyquist limit. A fully open cabinet passes every host frame.
// Each pole feeds f + (1-f) f² forward before the stored terms.
impl airwindows_dsp::resample::Direct<2> for State {
    fn direct(input: [f64; 2], params: &[f32; 2]) -> [f64; 2] {
        let [low, high] = params.map(f64::from);
        let pole = |f: f64| f + (1. - f) * f * f;
        let h = pole(high.powi(3));
        let removed = if h == 1. {
            1.
        } else {
            h * (1. - h.powi(21)) / (21. * (1. - h))
        };
        let gain = pole(low.max(0.002)).powi(13) * (1. - removed);
        input.map(|x| x * gain)
    }
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [low, high] = params.map(f64::from);
        let cutoffs = [low.max(0.002), high.powf(3.)];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame = self.cuts.process_at(dry, cutoffs, sample_rate);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
