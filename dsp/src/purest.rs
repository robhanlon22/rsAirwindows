//! Smooth the dB setting separately from the linear fade. Unity gain
//! leaves both samples and noise seeds untouched.
use crate::{Precision, console::Chase, noise};

// Stop the fade before the minimum gain (-40 dB) and smallest
// nonzero guard can produce a subnormal double. Leave one bit
// of headroom for rounding in the gain ramp.
const MIN_FADE: f64 = 2.0 * f64::MIN_POSITIVE / (noise::HIGH_GAIN_FLOOR * 0.01);

#[derive(Debug)]
pub struct Gain {
    gain: Chase,
    fade: f64,
    noise: noise::Stereo,
}

impl Default for Gain {
    fn default() -> Self {
        Self {
            gain: Chase::default(),
            fade: -90.,
            noise: Default::default(),
        }
    }
}

#[inline]
fn chase(current: f64, target: f64, speed: f64) -> f64 {
    (current * speed + target) / (speed + 1.)
}

impl Gain {
    fn advance(&mut self, fade: f64, fade_speed: f64, max_ratio: f64) {
        self.gain.advance_bounded(max_ratio);
        self.fade = chase(self.fade, fade, fade_speed);
    }

    fn settled(&self, fade: f64, fade_speed: f64) -> bool {
        self.gain.settled() && self.fade == chase(self.fade, fade, fade_speed)
    }

    /// Process a gain change with the original 44.1 kHz sample interval.
    pub fn apply(
        &mut self,
        precision: Precision,
        db: f64,
        fade: f64,
        fade_speed: f64,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.apply_at(precision, [db, fade], 44_100., fade_speed, left, right);
    }

    /// The fade divisor refers to the original response per design tick.
    /// Map its pole once per control block, independently of the gain chase.
    pub fn apply_at(
        &mut self,
        precision: Precision,
        [db, fade]: [f64; 2],
        rate: f64,
        fade_speed: f64,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let target = 10.0_f64.powf(db / 20.0);
        self.gain.set_at(target, rate, 44_100.);
        if self.fade < 0. {
            self.fade = fade;
        }
        let fade_speed = if rate == 44_100. {
            fade_speed
        } else {
            ((44_100. / rate) * fade_speed.recip().ln_1p())
                .exp_m1()
                .recip()
        };
        let unity = target == 1. && fade == 1.;
        let frames = left.iter_mut().zip(right);
        if self.settled(fade, fade_speed) {
            if unity {
                self.gain.snap();
                self.fade = 1.;
                return;
            }
            for (l, r) in frames {
                self.scale(precision, l, r);
            }
            return;
        }
        // A single -40 to +40 dB edit can multiply the first sample
        // several times despite the slow linear gain chase. Limit only
        // steep rises to 0.1 dB per 44.1 kHz tick. Keep the original
        // pole and the independent fade for ordinary movements.
        let max_ratio = 10_f64.powf(0.005 * (44_100. / rate));
        // Only a return to unity or a fade to zero needs endpoint checks.
        if !unity && fade > 0. {
            for (l, r) in frames {
                self.advance(fade, fade_speed, max_ratio);
                self.scale(precision, l, r);
            }
            return;
        }
        for (l, r) in frames {
            let previous = (self.gain.value(), self.fade);
            self.advance(fade, fade_speed, max_ratio);
            // Finish a return to unity when rounding stalls both ramps.
            if unity && previous == (self.gain.value(), self.fade) {
                self.gain.snap();
                self.fade = 1.;
                if self.gain.at_minimum_speed() {
                    return;
                }
                continue;
            }
            if self.fade < MIN_FADE {
                self.fade = 0.;
            }
            self.scale(precision, l, r);
        }
    }

    // Keep both ramp values in registers across samples on arm64.
    #[inline(always)]
    fn scale(&mut self, precision: Precision, l: &mut f64, r: &mut f64) {
        let gain = self.gain.value() * self.fade;
        if gain == 1. {
            return;
        }
        let frame = self.noise.high_gain_input(*l, *r).map(|x| x * gain);
        [*l, *r] = self.noise.output(frame, precision);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stationary_controls_match_single_steps_and_resume_the_same_ramp() {
        for precision in [Precision::Single, Precision::Double] {
            for (db, fade) in [(0., 1.), (0., 0.), (-6., 0.75)] {
                let mut block = Gain::default();
                let mut steps = Gain::default();
                for (level, amount) in [(db, fade), (db, fade), (3., 0.5)] {
                    let mut left = vec![0.125; 8192];
                    let mut right = vec![0.; 8192];
                    block.apply(precision, level, amount, 4000., &mut left, &mut right);
                    for (l, r) in left.into_iter().zip(right) {
                        let mut x = [0.125];
                        let mut y = [0.];
                        steps.apply(precision, level, amount, 4000., &mut x, &mut y);
                        assert_eq!((x[0], y[0]), (l, r));
                    }
                }
            }
        }
    }

    #[test]
    fn minimum_gain_cannot_push_the_last_sample_into_the_subnormal_range() {
        let mut fader = Gain::default();
        // Smoothing at -40 dB can settle just below 0.01.
        fader.apply(
            Precision::Double,
            -40.,
            1.,
            4000.,
            &mut vec![0.; 8192],
            &mut vec![0.; 8192],
        );
        for (level, input) in [
            (noise::DENORMAL_THRESHOLD, noise::DENORMAL_THRESHOLD),
            (noise::HIGH_GAIN_FLOOR, 0.),
        ] {
            fader.fade = f64::MIN_POSITIVE / (level * 0.01) * 1.00025;
            fader.noise.left = 1;
            let mut l = [input];
            fader.apply(Precision::Double, -40., 0., 4000., &mut l, &mut [0.]);
            assert_eq!(l, [0.]);
        }
    }

    #[test]
    fn mute_stops_before_subnormal_history_but_keeps_both_seeds_moving() {
        let mut fader = Gain {
            fade: MIN_FADE * 1.0001,
            ..Gain::default()
        };
        let mut expected = noise::Stereo::default();
        for _ in 0..3 {
            let mut left = [1.; 31];
            let mut right = [-1.; 31];
            fader.apply(Precision::Single, 0., 0., 4000., &mut left, &mut right);
            assert_eq!(fader.fade, 0.);
            assert_eq!([left, right], [[0.; 31]; 2]);
            for _ in 0..31 {
                expected.advance();
            }
        }
        assert_eq!(fader.noise.left, expected.left);
        assert_eq!(fader.noise.right, expected.right);
    }
}
