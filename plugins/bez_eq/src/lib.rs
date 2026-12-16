//! BezEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

use airwindows_dsp::bez_eq::Interpolator;

#[derive(Default)]
struct State {
    mid: Interpolator,
    bass: Interpolator,
    noise: noise::Stereo,
}

fn interval(frequency: f64, floor: f64) -> f64 {
    1.0 / (1.0 / frequency.clamp(floor, 1.0)).floor()
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, upper, mid, lower, bass] = params.map(f64::from);
        let [treble, mid, bass] = [treble, mid, bass].map(|gain| {
            let gain = gain * 2.0;
            gain * gain
        });
        let scale = math::scale(rate);
        let upper = interval(upper / scale, 0.01);
        let lower = interval(lower.powf(4.0) / scale, 0.0001);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            // Both curves sample the original signal, at different intervals.
            let middle = self.mid.sample::<false>(input, upper, 1.0);
            let low = self.bass.sample::<false>(input, lower, 1.0);
            let frame = std::array::from_fn(|i| {
                low[i] * bass + (middle[i] - low[i]) * mid + (input[i] - middle[i]) * treble
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
