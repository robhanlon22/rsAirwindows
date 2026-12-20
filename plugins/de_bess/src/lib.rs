//! DeBess · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};
use metadata::MODES;

// Subtract only the sibilance band. Monitoring returns the removed component.
impl airwindows_dsp::resample::Direct<5> for State {
    fn direct(input: [f64; 2], p: &[f32; 5]) -> [f64; 2] {
        input.map(|x| x * (1. - f64::from(p[4])))
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 5>;
airwindows_dsp::plugin!(stereo, Monitor, metadata::METADATA);

// Select the mode before smoothing its contribution. Both the native
// return and the removed band then follow the same delayed crossfade.
// Sharpness remains a detector history length.
#[derive(Default)]
struct Monitor(airwindows_dsp::ramp::Continuous<Clocked, 5, 0b11101>);

impl Kernel<5> for Monitor {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self(airwindows_dsp::Kernel::prepared(c))
    }
    fn reset(&mut self) {
        self.0.reset();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut settings = *params;
        settings[4] = MODES.index(params[4]) as f32;
        self.0.render(precision, rate, &settings, left, right);
    }
}

// At maximum Sharp, 40 input samples give 39 slopes. Keep each
// adjacent product once, including while the window is narrow.
const PRODUCTS: usize = 38;

struct Channel {
    previous: f64,
    last_slope: f64,
    products: [f64; PRODUCTS],
    next: usize,
    ratio: [f64; 2],
    low: [f64; 2],
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            previous: 0.,
            last_slope: 0.,
            products: [0.; PRODUCTS],
            next: 0,
            ratio: [1.; 2],
            low: [0.; 2],
        }
    }
}

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    lane: usize,
    noise: noise::Stereo,
}

struct Settings {
    history_len: usize,
    sharpness: f64,
    intensity: f64,
    speed: f64,
    depth: f64,
    filter: f64,
}

impl Channel {
    fn sibilance(&mut self, x: f64, s: &Settings) -> f64 {
        let slope = x - self.previous;
        self.previous = x;
        let scaled = slope / 1.3;
        let newest = self.last_slope * scaled;
        self.last_slope = slope;
        self.products[self.next] = newest;
        self.next = (self.next + 1) % PRODUCTS;

        // The detector is capped at Intense. Its unbounded result
        // starts at one, so a lower cap is independent of all products.
        if s.intensity <= 1. {
            return s.intensity;
        }

        let change = |a: f64, b: f64| (a - b).abs() * s.sharpness * s.sharpness;
        let adjacent = if s.history_len == 0 { 0. } else { newest };
        let first = change(slope * scaled, adjacent);
        let mut sense = first;

        // Preserve the original oldest-to-newest multiplication order
        // and close the active window against zero at every width.
        let start = (self.next + PRODUCTS - s.history_len) % PRODUCTS;
        let (before, after) = self.products.split_at(start);
        let mut older = 0.;
        for &value in after.iter().chain(before).take(s.history_len) {
            let factor = change(value, older);
            older = value;
            if factor < 1. {
                sense *= factor;
                // Intensity never exceeds 8192. Even its square cannot
                // make this contribution large enough to change 1.0.
                if sense < 1e-30 {
                    return 1.;
                }
            }
        }

        // The first difference both initializes the detector and,
        // when below unity, contributes the final multiplier.
        if first < 1. {
            sense *= first;
        }
        (1.0 + s.intensity * s.intensity * sense).min(s.intensity)
    }

    fn reduce(&mut self, x: f64, lane: usize, s: &Settings) -> f64 {
        let sense = self.sibilance(x, s);
        let low = &mut self.low[lane];
        *low = math::one_pole(*low, x, s.filter);
        let ratio = &mut self.ratio[lane];
        *ratio = noise::flush_tiny((*ratio * (1.0 - s.speed) + sense * s.speed).min(s.depth));
        if *ratio > 1.0 {
            *low + (x - *low) / *ratio
        } else {
            x
        }
    }
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        for channel in &mut self.channels {
            *channel = Channel::default();
        }
        self.lane = 0;
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[intense, sharp, depth, filter, mode] = params;
        let sharpness = (f64::from(sharp) * 40.).max(2.);
        let settings = Settings {
            history_len: sharpness as usize - 2,
            sharpness,
            intensity: f64::from(intense).powf(5.) * (8192. / math::scale(sample_rate)),
            speed: 0.1 / sharpness,
            depth: 1. / (f64::from(depth) + 0.0001),
            filter: f64::from(filter),
        };
        let monitoring = f64::from(mode);
        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            let a = self.channels[0].reduce(x, self.lane, &settings);
            let b = self.channels[1].reduce(y, self.lane, &settings);
            self.lane ^= 1;
            let frame = math::mix([a, b], [*l - a, *r - b], monitoring);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Recalculate each slope from the full input history, independently
    // of the ring cursor. A changing width must not change what's stored.
    fn recompute(x: &[f64; 40], sharp: f64, intensity: f64) -> f64 {
        let end = sharp as usize;
        let slope = |i: usize| x[i] - x[i + 1];
        let mut motion = [0.; 40];
        motion[0] = slope(0) * (slope(0) / 1.3);
        for (i, m) in motion.iter_mut().enumerate().take(end - 1).skip(1) {
            *m = slope(i) * (slope(i - 1) / 1.3);
        }
        let change = |i: usize| (motion[i] - motion[i + 1]).abs() * sharp * sharp;
        let mut sense = change(0);
        for i in (0..end - 1).rev() {
            let factor = change(i);
            if factor < 1. {
                sense *= factor;
            }
        }
        (1. + intensity * intensity * sense).min(intensity)
    }

    #[test]
    fn rolling_detector_matches_a_fresh_window_across_width_changes() {
        let mut ch = Channel::default();
        let mut input = [0.; 40];
        for i in 0..1024 {
            let x = (f64::from(i) * 1.73).sin() * [0., 0.04, 0.7, 1.1][(i / 53 % 4) as usize];
            input.rotate_right(1);
            input[0] = x;
            let sharpness = (f64::from(i * 37 % 81) * 0.5).max(2.);
            let intensity = [0., 1., 4., 172., 8192.][(i / 13 % 5) as usize];
            let s = Settings {
                history_len: sharpness as usize - 2,
                sharpness,
                intensity,
                speed: 0.,
                depth: 1.,
                filter: 0.,
            };
            assert_eq!(
                ch.sibilance(x, &s),
                recompute(&input, sharpness, intensity),
                "sample {i}"
            );
        }
    }

    #[test]
    fn a_long_inactive_detector_keeps_no_subnormal_ratio() {
        let mut ch = Channel::default();
        let s = Settings {
            history_len: 38,
            sharpness: 40.,
            intensity: 0.,
            speed: 0.0025,
            depth: 1.,
            filter: 0.,
        };
        for _ in 0..300_000 {
            ch.reduce(0., 0, &s);
        }
        assert_eq!(ch.ratio, [0., 1.]);
    }
}
