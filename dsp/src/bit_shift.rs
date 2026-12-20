//! Discrete gains used in the bit-shift, console and waveshaper controls.
//! Each step halves the signal. The last step mutes it completely.

/// Smooth the exponent for the wide-range level controls. Interpolating
/// the gain itself would jump from unity to tens of times unity in a
/// single frame. The stationary multiplier is always an exact power of two.
#[derive(Debug, Default)]
pub struct Shift {
    stages: [crate::ramp::Control; 5],
    settled: Option<(i32, f64)>,
}

impl Shift {
    #[inline]
    pub fn follow(&mut self, steps: i32, rate: f64) -> f64 {
        if let Some((last, gain)) = self.settled
            && last == steps
        {
            return gain;
        }
        // A single bit at the top of the range can add 32768 to
        // the multiplier. Spread changes of slope over five 0.4 ms
        // stages, preserving the same two-ms settling time.
        let frames = (rate * 0.0004) as usize;
        let mut value = f64::from(steps);
        let mut settled = true;
        for control in &mut self.stages {
            value = control.follow(value, frames);
            settled &= value == f64::from(steps);
        }
        if settled {
            let gain = 2_f64.powi(steps);
            self.settled = Some((steps, gain));
            gain
        } else {
            self.settled = None;
            value.exp2()
        }
    }
}

/// Show the discrete gain in dB. The uneven step widths are part of the
/// control law, so the host retains continuous travel for automation.
pub const fn volume(name: &'static str) -> crate::Parameter {
    crate::Parameter::new(name, 0.5)
        .custom(
            |x| 20.0 * gain(volume_steps(x as f32)).log10(),
            parse_volume,
        )
        .unit("dB")
}

fn parse_volume(text: &str) -> Option<f64> {
    if text.eq_ignore_ascii_case("-inf") {
        return Some(0.0);
    }
    let db = text.parse::<f64>().ok()?;
    let db_per_bit = 20.0 * std::f64::consts::LOG10_2;
    // Allow the last decimal of a rounded endpoint, then choose the
    // nearest step. Use its midpoint to survive the conversion to f32.
    if !(-16.0 * db_per_bit - 0.00005..=2.0 * db_per_bit + 0.00005).contains(&db) {
        return None;
    }
    let steps = (-db / db_per_bit).round();
    Some((2.0 / (steps + 3.5) - 0.1).min(1.0))
}

pub fn volume_steps(volume: f32) -> i32 {
    (1.0 / (f64::from(volume) * 0.5 + 0.05)).floor() as i32 - 3
}

pub fn gain(steps: i32) -> f64 {
    if steps >= 17 {
        0.0
    } else {
        2.0_f64.powi(-steps.max(-2))
    }
}

/// Pan attenuates only the opposite side outside the center dead band.
pub fn pan(steps: i32, position: f32) -> [f64; 2] {
    let balance = f64::from(position) * 2.0 - 1.0;
    let direct = gain(steps);
    if balance.abs() <= 0.25 {
        return [direct; 2];
    }

    // Beyond 19 steps even the loudest setting (+2 bits) is silent.
    // Cap before conversion so adding the base steps can never wrap.
    let remaining = 1.0 - balance.abs();
    let extra = if remaining > 0.0 {
        (1.0 / remaining).min(19.0) as i32
    } else {
        19
    };
    let far = gain(steps + extra);
    if balance > 0.0 {
        [far, direct]
    } else {
        [direct, far]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gain_edits_choose_the_same_step_after_float32_rounding() {
        const DESC: crate::Metadata = crate::Metadata::stereo("Gain", &[volume("Volume")]);
        for step in -2..=17 {
            let db = format!("{:.4}", 20.0 * gain(step).log10());
            let x = DESC.parse_display(0, &db).unwrap();
            assert_eq!(volume_steps(x as f32), step);
        }
        assert_eq!(DESC.parse_display(0, "12.05"), None);
        assert_eq!(DESC.parse_display(0, "-97"), None);
    }

    #[test]
    fn attenuation_steps_are_exact_including_boost_and_mute() {
        assert_eq!(gain(-2), 4.0);
        assert_eq!(gain(-1), 2.0);
        for bits in 0..=16 {
            assert_eq!(gain(bits), 1.0 / f64::from(1 << bits));
        }
        assert_eq!(gain(17), 0.0);
    }

    #[test]
    fn pan_is_symmetric_and_includes_the_dead_band_edges() {
        for steps in -2..=17 {
            for position in [0.375, 0.5, 0.625] {
                assert_eq!(pan(steps, position), [gain(steps); 2]);
            }
            assert_eq!(pan(steps, 0.0), [gain(steps), 0.0]);
            assert_eq!(pan(steps, 1.0), [0.0, gain(steps)]);
            assert_eq!(pan(steps, 0.25), [gain(steps), gain(steps + 2)]);
            assert_eq!(pan(steps, 0.75), [gain(steps + 2), gain(steps)]);
        }
    }
}
