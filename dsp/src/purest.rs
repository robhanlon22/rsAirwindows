//! Smooth the dB setting separately from the linear fade. Unity gain
//! leaves both samples and noise seeds untouched.
use crate::{Precision, noise};

const MIN_SPEED: f64 = 350.0;

// Stop the fade before the minimum gain (-40 dB) and smallest
// admitted input can produce a subnormal double. Leave one bit
// of headroom for rounding in the gain ramp.
const MIN_FADE: f64 = 2.0 * f64::MIN_POSITIVE / (noise::DENORMAL_THRESHOLD * 0.01);

#[derive(Debug)]
pub struct Gain {
    decibels: f64,
    gain: f64,
    fade: f64,
    speed: f64,
    noise: noise::Stereo,
}

impl Default for Gain {
    fn default() -> Self {
        Self {
            decibels: -90.0,
            gain: -90.0,
            fade: -90.0,
            speed: MIN_SPEED,
            noise: Default::default(),
        }
    }
}

#[inline]
fn chase(current: f64, target: f64, speed: f64) -> f64 {
    (current * speed + target) / (speed + 1.)
}

impl Gain {
    fn set_target(&mut self, db: f64, fade: f64) -> f64 {
        if self.decibels != db {
            self.speed = (self.speed * 2.0).min(2500.0);
            self.decibels = db;
        }
        let target = 10.0_f64.powf(db / 20.0);
        if self.gain < -60.0 {
            self.gain = target;
        }
        if self.fade < 0.0 {
            self.fade = fade;
        }
        target
    }

    fn advance(&mut self, target: f64, fade: f64, fade_speed: f64) {
        self.speed = (self.speed * 0.9999 - 0.01).max(MIN_SPEED);
        self.gain = chase(self.gain, target, self.speed);
        self.fade = chase(self.fade, fade, fade_speed);
    }

    // The speed sets the response to the next gain change. Let it
    // finish falling even if both levels have stopped moving.
    fn settled(&self, target: f64, fade: f64, fade_speed: f64) -> bool {
        self.speed == MIN_SPEED
            && self.gain == chase(self.gain, target, MIN_SPEED)
            && self.fade == chase(self.fade, fade, fade_speed)
    }

    pub fn apply(
        &mut self,
        precision: Precision,
        db: f64,
        fade: f64,
        fade_speed: f64,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let target = self.set_target(db, fade);
        let unity = target == 1. && fade == 1.;
        let frames = left.iter_mut().zip(right);
        if self.settled(target, fade, fade_speed) {
            if unity {
                self.gain = 1.;
                self.fade = 1.;
                return;
            }
            for (l, r) in frames {
                self.scale(precision, l, r);
            }
            return;
        }
        // Keep the two chases independent during ordinary automation.
        // Only a return to unity or a fade to zero needs endpoint checks.
        if !unity && fade > 0. {
            for (l, r) in frames {
                self.advance(target, fade, fade_speed);
                self.scale(precision, l, r);
            }
            return;
        }
        for (l, r) in frames {
            let previous = (self.gain, self.fade);
            self.advance(target, fade, fade_speed);
            // Finish a return to unity when rounding stalls both ramps.
            if unity && previous == (self.gain, self.fade) {
                self.gain = 1.;
                self.fade = 1.;
                if self.speed == MIN_SPEED {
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
        let gain = self.gain * self.fade;
        if gain == 1. {
            return;
        }
        let frame = self.noise.input(*l, *r).map(|x| x * gain);
        let output = self.noise.output(frame, precision);
        // Dither at the exponent of zero can make a fade louder again.
        [*l, *r] = std::array::from_fn(|ch| {
            if precision.is_single() && frame[ch] as f32 == 0. {
                0.
            } else {
                output[ch]
            }
        });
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
        fader.fade = f64::MIN_POSITIVE / (noise::DENORMAL_THRESHOLD * 0.01) * 1.00025;
        let mut l = [noise::DENORMAL_THRESHOLD];
        fader.apply(Precision::Double, -40., 0., 4000., &mut l, &mut [0.]);
        assert_eq!(l, [0.]);
    }

    #[test]
    fn mute_stops_before_subnormal_history_but_keeps_both_seeds_moving() {
        let mut fader = Gain {
            decibels: 0.,
            gain: 1.,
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
