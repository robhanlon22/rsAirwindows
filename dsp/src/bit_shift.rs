//! Discrete gains used in the bit-shift, console and waveshaper controls.
//! Each step halves the signal. The last step mutes it completely.

pub(crate) fn volume_steps(volume: f32) -> i32 {
    (1.0 / (f64::from(volume) * 0.5 + 0.05)).floor() as i32 - 3
}

pub(crate) fn gain(steps: i32) -> f64 {
    if steps >= 17 {
        0.0
    } else {
        2.0_f64.powi(-steps.max(-2))
    }
}

/// Pan attenuates only the opposite side outside the center dead band.
pub(crate) fn pan(steps: i32, position: f32) -> [f64; 2] {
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
