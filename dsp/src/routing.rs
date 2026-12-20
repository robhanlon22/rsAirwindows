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
            let [sum, difference] = sum_difference(self.noise.input(*l, *r));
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
    tick: u32,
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
        let interval = ((f64::from(minutes) * 9.0 + 1.0) * 60.0 * rate) as u32;
        let fade = (rate * 0.1) as u32;
        for (l, r) in left.iter_mut().zip(right) {
            self.tick += 1;
            if self.tick > interval * 2 {
                self.tick = 0;
            }
            let dry = [*l, *r];
            [*l, *r] = if self.tick < interval {
                if self.tick < fade {
                    crossfade(alternate(dry), dry, self.tick, fade)
                } else {
                    dry
                }
            } else {
                crossfade(dry, alternate(dry), self.tick - interval, fade)
            };
        }
    }
}

fn crossfade(from: [f64; 2], to: [f64; 2], elapsed: u32, duration: u32) -> [f64; 2] {
    if elapsed >= duration {
        return to;
    }
    let t = f64::from(elapsed) / f64::from(duration);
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
        let mut timer = FlipTimer { tick: 5998 };
        let mut l = [1.; 13];
        let mut r = [-1.; 13];
        timer.render(100.0, 0.0, &mut l, &mut r, |[l, r]| [r, l]);
        assert_eq!([l[0], l[1], l[6], l[11]], [1.0, 1.0, 0.0, -1.0]);
        timer.tick = 12000;
        timer.render(100.0, 0.0, &mut [1.0], &mut [-1.0], |[l, r]| [r, l]);
        assert_eq!(timer.tick, 0);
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
