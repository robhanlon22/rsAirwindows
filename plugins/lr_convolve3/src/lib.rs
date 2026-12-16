//! LRConvolve3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    envelope: f64,
    noise: noise::Stereo,
}

impl State {
    fn modulate(&mut self, carrier: f64, input: f64, smooth: f64) -> f64 {
        let level = input.abs();
        // A rising edge sets the envelope immediately. Feed the release
        // back so a transient can no longer hold the gate open.
        let peak = self.envelope.max(level);
        self.envelope = peak * smooth + level * (1.0 - smooth);
        if self.envelope > 0.0 {
            ((carrier.abs() / self.envelope).sqrt() * self.envelope).copysign(carrier)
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
        let smooth = f64::from(smooth).powf(4.) * (0.5 / math::scale(sample_rate));
        let swap = channel > 0.5;
        for (l, r) in left.iter_mut().zip(right) {
            // The square root lifts small denormal guards into the audio band.
            let [left, right] = self.noise.high_gain_input(*l, *r);
            let (carrier, trigger) = if swap { (right, left) } else { (left, right) };
            let output = self.modulate(carrier, trigger, smooth);
            [*l, *r] = self.noise.output_decorrelated([output; 2], precision);
        }
    }
}
