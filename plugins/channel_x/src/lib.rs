//! ChannelX · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::console::{channel, purest};
use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, console, math, noise};

const MODES: Menu = Menu::new(&["Neve", "API", "SSL", "Teac", "Mackie"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChannelX",
    "rschaX",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0)
            .curve(|x| (x * 200.0).trunc())
            .unit("%"),
        Parameter::new("Output", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bank: usize,
    bass: [[f64; 2]; 2],
    slew: [channel::Slew; 2],
    bias: [[purest::Compensation; 2]; 2],
    shape: [purest::Compensation; 2],
}

fn biased_sample(sample: f64, bass: f64, compensation: &mut purest::Compensation) -> f64 {
    if bass.abs() <= 1.18e-37 {
        return sample;
    }
    let shaped = console::curve::bias(sample, bass * 0.96);
    compensation.apply(sample, shaped)
}

fn polynomial_drive(drive: &channel::Drive, dry: f64) -> f64 {
    let x = dry.clamp(-1.0, 1.0);
    let thick = purest::sine_series(x * 1.57079633);
    let x = x * 1.2533141373155;
    let spiral = purest::sine_series(x * x.abs()) / if x == 0.0 { 1.0 } else { x.abs() };
    drive.blend(dry, spiral, thick)
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[desk, drive, output] = params;
        let trim = f64::from(output);
        let scale = math::scale(rate);
        let model = channel::Model::new(MODES.index(desk), scale);
        let drive = channel::Drive::new(drive);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                let low = drive.track_bass(input[i], bass, model.bass);
                let dry = biased_sample(input[i], low, &mut self.bias[bank][i]) - low * 0.92;
                // Limit the reference as well as the curve. A large difference
                // here is amplified again and stored in the slew detector.
                let dry = dry.clamp(-8.0, 8.0);
                let driven = self.shape[i].apply(dry, polynomial_drive(&drive, dry));
                let limited = self.slew[i].limit(driven, model.slew);
                limited * trim
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bias_compensation_survives_a_loud_impulse_at_partial_drive() {
        for peak in [16.0, 128.0, 4096.0, f64::from(f32::MAX)] {
            let mut processor = (DESCRIPTOR.create)();
            let mut left = [0.0; 256];
            let mut right = [0.0; 256];
            left[0] = peak;
            right[0] = -peak;
            processor.process_f32(44100.0, &[1.0, 0.25, 1.0], &mut left, &mut right);
            assert!(left.iter().chain(&right).all(|x| x.abs() < 32.0), "{peak}");
        }
    }

    #[test]
    fn extreme_drive_does_not_poison_the_bass_history() {
        for precision in [
            airwindows_dsp::Precision::Single,
            airwindows_dsp::Precision::Double,
        ] {
            let mut channel = State::default();
            let mut left = [4096.0; 256];
            let mut right = [-4096.0; 256];
            let controls = [1.0; 3];
            channel.render(precision, 44100.0, &controls, &mut left, &mut right);
            assert!(left.iter().chain(&right).all(|x| x.is_finite()));
            left.fill(0.0);
            right.fill(0.0);
            channel.render(precision, 44100.0, &controls, &mut left, &mut right);
            assert!(left[255].abs() < 1e-4 && right[255].abs() < 1e-4);
        }
    }
}
