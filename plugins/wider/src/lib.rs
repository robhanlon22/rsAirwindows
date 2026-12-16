//! Wider · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, delay::History, math, noise, routing};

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

#[derive(Default)]
struct State {
    delay: History<[f64; 1], 64>,
    noise: noise::Stereo,
}
fn shape(sample: f64, drive: f64) -> f64 {
    if drive == 0.0 {
        return sample;
    }
    let angle = (sample.abs() * clip::SINE_LIMIT).min(clip::SINE_LIMIT);
    let shaped = if drive > 0.0 {
        angle.sin()
    } else {
        1.0 - angle.cos()
    };
    let mix = drive.abs();
    if sample > 0.0 {
        sample * (1.0 - mix) + shaped * mix
    } else {
        sample * (1.0 - mix) - shaped * mix
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [width, center, wet] = params.map(f64::from);
        let side_drive = width * 2.0 - 1.0;
        let mid_drive = center * 2.0 - 1.0;
        // Raising the difference to an even power always delays the side.
        // Maximum delay at 192 kHz is under 44 frames.
        let offset = ((side_drive - mid_drive) / 2.).sin().powf(4.) * 20. * math::scale(rate);
        let wet = wet * 0.5;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let [mid, side] = routing::sum_difference(input);
            let mid = shape(mid, mid_drive);
            let [side] = self.delay.push_delayed([shape(side, side_drive)], offset);
            let frame = [
                input[0] * (1.0 - wet) + (mid + side) * wet,
                input[1] * (1.0 - wet) + (mid - side) * wet,
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
