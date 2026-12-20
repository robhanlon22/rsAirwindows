//! Isolator3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, filters::sections::IsolatorBank, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Lookahead<State, 2, ()>, 2>,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    previous: Option<f64>,
    lower: IsolatorBank,
    upper: IsolatorBank,
    clip_l: clip::ClipOnly2,
    clip_r: clip::ClipOnly2,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [iso, q] = params.map(f64::from);
        let lower = ((iso * 2.0 - 1.0) * (1.0 - q) + iso * q).max(0.0);
        let upper = (iso * 2.0 * (1.0 - q) + iso * q).min(1.0);
        // Lookahead always feeds the bank at 44.1 kHz. The exponent is
        // exactly two. A runtime pow and its optimized square can round
        // differently, particularly after blending the two controls.
        let cutoff = |position: f64| (position * position * 0.4999).max(0.00025);
        let lower = cutoff(lower);
        if let Some(old) = self.previous.replace(lower)
            && old > lower
        {
            // Falling from near Nyquist releases energy stored in both
            // cascades. Transfer only the ratio of the old to new
            // integrator normalization, never amplify either bank.
            let width = |f: f64| (std::f64::consts::PI * f).cos();
            let factor = width(old) / width(lower);
            self.lower.attenuate(factor);
            self.upper.attenuate(factor);
        }
        self.lower.tune(lower, 1.0);
        self.upper.tune(cutoff(upper), 1.0);

        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let bass = self.lower.filter(dry, ramp::Ramp::END);
            self.lower.bound::<4096>();
            let above_lower = std::array::from_fn(|i| dry[i] - bass[i]);
            let [low_l, low_r] = self.upper.filter(above_lower, ramp::Ramp::END);
            self.upper.bound::<4096>();
            let clipped = [self.clip_l.process(low_l), self.clip_r.process(low_r)];
            [*l, *r] = self.noise.output(clipped, precision);
        }
    }
}
