//! Stereo routing and mid/side processing. Sum and difference are unscaled
//! until the decoder so each gain stage retains its original headroom.
use crate::{Kernel, Precision, noise::Stereo};

pub fn sum_difference([left, right]: [f64; 2]) -> [f64; 2] {
    [left + right, left - right]
}

pub fn decode(mid: f64, side: f64) -> [f64; 2] {
    [(mid + side) / 2.0, (mid - side) / 2.0]
}

pub fn apply_gains(left: &mut [f64], right: &mut [f64], gains: [f64; 2]) {
    for (channel, gain) in [left, right].into_iter().zip(gains) {
        for sample in channel {
            *sample *= gain;
        }
    }
}

#[derive(Debug, Default)]
pub struct Trim<const RANGE_DB: u8> {
    noise: Stereo,
    gains: crate::ramp::Gains<4>,
}

impl<const RANGE_DB: u8> Trim<RANGE_DB> {
    fn gain(control: f32) -> f64 {
        let range = f64::from(RANGE_DB);
        10.0f64.powf((f64::from(control) * range - range * 0.5) / 20.0)
    }
}

impl<const RANGE_DB: u8> Kernel<5> for Trim<RANGE_DB> {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [l, r, mid, side, master] = params.map(Self::gain);
        let gains = [l * (master * 0.5), r * (master * 0.5), mid, side];
        for (l, r) in left.iter_mut().zip(right) {
            let [left, right, mid, side] = self.gains.follow(gains, rate);
            // EveryTrim can compound the channel, mid/side and master boosts.
            let [sum, difference] = sum_difference(if RANGE_DB >= 24 {
                self.noise.high_gain_input(*l, *r)
            } else {
                self.noise.input(*l, *r)
            });
            let [a, b] = sum_difference([sum * mid, difference * side]);
            [*l, *r] = self.noise.output([a * left, b * right], precision);
        }
    }
}

#[derive(Debug, Default)]
pub struct SideFilter {
    low: f64,
    noise: Stereo,
}

impl SideFilter {
    pub fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        cutoff: f32,
        left: &mut [f64],
        right: &mut [f64],
        select: impl Fn(f64, f64) -> f64,
    ) {
        let filter = crate::math::Lowpass::new(f64::from(cutoff).powf(3.0), rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [mid, side] = sum_difference(self.noise.input(*l, *r));
            let low = filter.process(&mut self.low, side);
            let output = decode(mid, select(side, low));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[derive(Debug, Default)]
pub struct FlipTimer {
    elapsed: f64,
    interval: f64,
    fade_age: f64,
    reversed: bool,
}

impl FlipTimer {
    pub fn render(
        &mut self,
        rate: f64,
        minutes: f32,
        left: &mut [f64],
        right: &mut [f64],
        alternate: impl Fn([f64; 2]) -> [f64; 2],
    ) {
        let interval = (f64::from(minutes) * 9.0 + 1.0) * 60.0 * rate;
        let fade = rate * 0.1;
        if interval != self.interval {
            // Retain the fraction of the current side that has played.
            // Editing the period must not restart or skip an active fade.
            if self.interval != 0.0 {
                self.elapsed *= interval / self.interval;
            }
            self.interval = interval;
        }
        for (l, r) in left.iter_mut().zip(right) {
            self.elapsed += 1.0;
            self.fade_age += 1.0;
            if self.elapsed >= interval {
                self.elapsed -= interval;
                self.fade_age = self.elapsed;
                self.reversed = !self.reversed;
            }
            let dry = [*l, *r];
            [*l, *r] = if self.reversed {
                crossfade(dry, alternate(dry), self.fade_age, fade)
            } else if self.fade_age < fade {
                crossfade(alternate(dry), dry, self.fade_age, fade)
            } else {
                dry
            };
        }
    }
}

fn crossfade(from: [f64; 2], to: [f64; 2], elapsed: f64, duration: f64) -> [f64; 2] {
    if elapsed >= duration {
        return to;
    }
    let t = elapsed / duration;
    // Compute the smaller contribution first, as in the original timers.
    let (a, b, mix) = if t < 0.5 {
        (to, from, t)
    } else {
        (from, to, 1.0 - t)
    };
    std::array::from_fn(|i| a[i] * mix + b[i] * (1.0 - mix))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timer_crossfades_in_both_directions() {
        let mut timer = FlipTimer {
            elapsed: 5998.0,
            interval: 6000.0,
            fade_age: 5998.0,
            reversed: false,
        };
        let mut l = [1.; 13];
        let mut r = [-1.; 13];
        timer.render(100.0, 0.0, &mut l, &mut r, |[l, r]| [r, l]);
        assert_eq!([l[0], l[1], l[6], l[11]], [1.0, 1.0, 0.0, -1.0]);
        timer.elapsed = 5999.0;
        l.fill(1.0);
        r.fill(-1.0);
        timer.render(100.0, 0.0, &mut l, &mut r, |[l, r]| [r, l]);
        assert_eq!([l[0], l[5], l[10]], [-1.0, 0.0, 1.0]);
        assert_eq!(timer.elapsed, 12.0);
    }

    #[test]
    fn edits_preserve_the_current_side_and_fade_time() {
        for rate in [44100., 48000., 88200., 96000., 176400., 192000.] {
            let interval = 60.0 * rate;
            let mut timer = FlipTimer {
                elapsed: interval - 0.75,
                interval,
                fade_age: interval,
                reversed: false,
            };
            let mut sample = |minutes| {
                let mut l = [1.0];
                timer.render(rate, minutes, &mut l, &mut [-1.0], |[l, r]| [r, l]);
                l[0]
            };
            for i in 0..=(rate * 0.1) as usize {
                let x = sample((i % 2) as f32);
                let expected = 1.0 - 2.0 * ((i as f64 + 0.25) / (0.1 * rate)).min(1.0);
                assert!((x - expected).abs() < 1e-12);
            }
            let half = interval * 0.5;
            timer.elapsed = half;
            timer.render(rate, 1.0, &mut [1.], &mut [-1.], |[l, r]| [r, l]);
            assert!(timer.reversed);
            assert_eq!(timer.elapsed, 10.0 * half + 1.0);
        }
    }
}

pub type Carrier<T> = crate::resample::Calibrated<T, 2, (), 44100, Instant>;

/// The signed geometric mean passes without conversion. Isolate the
/// smoothed envelope contribution on its design grid and fade the two
/// choices of carrier independently on each clock.
#[derive(Debug, Default)]
pub struct Instant([crate::ramp::Crossfade<usize>; 2]);
impl crate::resample::Routing<2> for Instant {
    fn direct<R: crate::resample::Direct<2>>(
        &mut self,
        input: [f64; 2],
        p: &[f32; 2],
        rate: f64,
        design: bool,
    ) -> [f64; 2] {
        let level = (input[0].abs() * input[1].abs()).sqrt();
        self.0[usize::from(design)].render(usize::from(p[1] > 0.5), rate, |ch| {
            [level.copysign(input[ch]); 2]
        })
    }
}
