//! LRConvolve3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::routing::Carrier<State>, 2, 1>,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    envelope: [f64; 2],
    select: airwindows_dsp::ramp::Crossfade<usize>,
    noise: noise::Stereo,
}

impl State {
    fn modulate(envelope: &mut f64, carrier: f64, input: f64, smooth: f64) -> f64 {
        let level = input.abs();
        // A rising edge sets the envelope immediately. Feed the release
        // back so a transient can no longer hold the gate open.
        let peak = envelope.max(level);
        *envelope = peak * smooth + level * (1.0 - smooth);
        if *envelope > 0.0 {
            ((carrier.abs() / *envelope).sqrt() * *envelope).copysign(carrier)
        } else {
            carrier
        }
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
        let &[smooth, channel] = params;
        let smooth = 0.5 * f64::from(smooth).powf(4.);
        let swap = channel > 0.5;
        for (l, r) in left.iter_mut().zip(right) {
            // The square root lifts small denormal guards into the audio band.
            let [left, right] = self.noise.high_gain_input(*l, *r);
            let levels = [
                Self::modulate(&mut self.envelope[0], left, right, smooth),
                Self::modulate(&mut self.envelope[1], right, left, smooth),
            ];
            let output = self
                .select
                .render(usize::from(swap), sample_rate, |i| [levels[i]; 2]);
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
