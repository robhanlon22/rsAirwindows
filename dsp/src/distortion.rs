//! Transfer curves shared by Distortion, Focus and the standalone shapers.
use crate::{Menu, console::curve};

/// A two-stage four ms ramp for gains feeding a hard knee or a
/// slew dead zone. At 48 kHz the ordinary two ms transition still
/// crosses these boundaries abruptly during 32-frame edits.
pub type Smoothed<T, const N: usize> = crate::ramp::Continuous<T, N, { u64::MAX }, DriveMotion>;

#[derive(Debug, Default)]
pub struct DriveMotion;
impl<const N: usize> crate::ramp::Retarget<N> for DriveMotion {
    const DURATION_SCALE: f64 = 2.;
}

pub const MODES: Menu = Menu::new(&["Density", "Drive", "Spiral", "Mojo", "Dyno"]);

#[expect(
    clippy::approx_constant,
    reason = "Density uses this rounded sine limit"
)]
fn density(x: f64) -> f64 {
    x.clamp(-1.570796326794897, 1.570796326794897).sin()
}

pub fn cubic(x: f64, amount: f64) -> f64 {
    let x = x.clamp(-1.0, 1.0);
    let amount = x.abs() * amount;
    x - x * amount * amount
}

pub fn mojo(sample: f64) -> f64 {
    let drive = sample.abs().powf(0.25);
    if drive > 0.0 {
        (sample * drive * std::f64::consts::PI * 0.5).sin() / drive * 0.987654321
    } else {
        sample
    }
}

pub fn dyno(sample: f64) -> f64 {
    let drive = sample.abs().powf(4.0);
    if drive > 0.0 {
        (sample * drive).sin() / drive * 1.1654321
    } else {
        sample
    }
}

/// Only Drive has a model-specific gain after the transfer curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shaper {
    index: usize,
    drive_gain: f64,
}

impl Shaper {
    pub fn new(control: f32, drive_gain: f64) -> Self {
        Self {
            index: MODES.index(control),
            drive_gain,
        }
    }

    pub fn apply(self, x: f64) -> f64 {
        match self.index {
            0 => density(x),
            1 => cubic(x, 0.6) * self.drive_gain,
            2 => curve::spiral(x.clamp(-1.2533141373155, 1.2533141373155)),
            3 => mojo(x),
            4 => dyno(x),
            _ => x,
        }
    }
}

/// HardVacuum and DrumSlam bend the signal twice with one slew-dependent bias.
#[expect(
    clippy::approx_constant,
    reason = "The original processors use a rounded slew limit"
)]
pub const SLEW_LIMIT: f64 = 3.1415926;
pub const SKEW_GAIN: f64 = 1.557079633;

pub fn skew(
    previous: &mut crate::delay::Interval,
    x: f64,
    aura: f64,
    window: crate::delay::FractionalTap,
) -> f64 {
    let change = x - previous.delay(x, window);
    let bend = change.abs().min(SLEW_LIMIT).sin();
    let signed = if change > 0.0 { bend } else { -bend };
    signed * aura * x * SKEW_GAIN
}

pub fn rectify(x: f64, skew: f64, drive: f64) -> f64 {
    let bent = (x.abs() + skew).min(crate::clip::SINE_LIMIT).sin();
    let wet = (bent * drive + skew).min(crate::clip::SINE_LIMIT).sin();
    if x > 0.0 { wet } else { -wet }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drive_gain_only_affects_the_cubic_mode() {
        for index in 0..5 {
            let control = index as f32 / 4.0;
            let a = Shaper::new(control, 1.5).apply(1.0);
            let b = Shaper::new(control, 1.6).apply(1.0);
            if index == 1 {
                assert_eq!(a, 0.64 * 1.5);
                assert_eq!(b, 0.64 * 1.6);
            } else {
                assert_eq!(a, b);
            }
        }
    }
}
