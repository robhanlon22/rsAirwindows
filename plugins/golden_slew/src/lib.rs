//! GoldenSlew · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, resample, slew};

// Delay each limit with its input so a CV hold starts on the edited frame.
airwindows_dsp::plugin!(stereo, Limiter, metadata::METADATA);

#[derive(Default)]
struct State {
    history: [[f64; 2]; 10],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    const GROUP_TICKS: bool = true;

    #[inline(always)]
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let limits = slew::thresholds(params[0], rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            for (last, threshold) in self.history.iter_mut().zip(limits) {
                frame = std::array::from_fn(|i| {
                    // These ten limits are nonnegative. Pick the original
                    // signed edge with one comparison per channel.
                    let change = frame[i] - last[i];
                    if change.abs() > threshold {
                        last[i] + threshold.copysign(change)
                    } else {
                        frame[i]
                    }
                });
                *last = frame;
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

// The ten interacting bounds produce strong low-frequency images on
// lower grids. Use 192 kHz for the cascade and keep each physical
// slope in the original 44.1 kHz units. Conversion below that grid
// waits 23 host frames for input and 24 for reconstruction.
const DELAY: usize = 47;

struct Limiter {
    path: resample::Serial<State, 1, 192000, 256>,
    incoming: [([f64; 2], f64); DELAY],
    cursor: usize,
    rate: f64,
    previous: [f64; 2],
    output: [f64; 2],
}
impl Default for Limiter {
    fn default() -> Self {
        Self {
            path: Default::default(),
            incoming: [([0.; 2], 0.); DELAY],
            cursor: 0,
            rate: 0.,
            previous: [0.; 2],
            output: [0.; 2],
        }
    }
}

impl Limiter {
    fn endpoint(&mut self, frame: [f64; 2], converted: [f64; 2], bound: f64) -> [f64; 2] {
        self.output = std::array::from_fn(|ch| {
            let input = frame[ch];
            let previous = self.output[ch];
            // Preserve small, unconstrained impulses at native bandwidth.
            // Fade to the cascade over the upper half of the slope budget,
            // accounting for both the input edge and any lagging output.
            let demand = (input - previous)
                .abs()
                .max((input - self.previous[ch]).abs());
            let target = if demand <= bound * 0.5 {
                input
            } else if demand >= bound {
                converted[ch]
            } else {
                input + (converted[ch] - input) * (2. * demand / bound - 1.)
            };
            // Ringing after reconstruction cannot exceed the actual
            // slope limit, including when the knob holds the output.
            slew::limit(target, previous, target - previous, bound)
        });
        self.previous = frame;
        self.output
    }
}

impl Kernel<1> for Limiter {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            path: airwindows_dsp::Kernel::prepared(c),
            incoming: [([0.; 2], 0.); DELAY],
            cursor: 0,
            rate: 0.,
            previous: [0.; 2],
            output: [0.; 2],
        }
    }
    fn reset(&mut self) {
        self.path.reset();
        self.rate = 0.;
    }

    fn accepts_curve(rate: f64) -> bool {
        (44_100.0..192_000.0).contains(&rate)
    }

    #[inline(never)]
    fn render_curve(
        &mut self,
        precision: Precision,
        rate: f64,
        curve: &[[f32; 1]],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.begin(rate);
        // Sixteen host frames require at most 70 design ticks, the
        // same scratch space as 32 frames at a 96 kHz design rate.
        for ((l, r), points) in left
            .chunks_mut(16)
            .zip(right.chunks_mut(16))
            .zip(curve.chunks(16))
        {
            self.convert::<true>(precision, rate, points, l, r);
        }
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.begin(rate);
        if rate == 192000. {
            return self.path.render(precision, rate, params, left, right);
        }
        for (l, r) in left.chunks_mut(DELAY).zip(right.chunks_mut(DELAY)) {
            self.convert::<false>(precision, rate, std::slice::from_ref(params), l, r);
        }
    }
}

impl Limiter {
    #[inline]
    fn begin(&mut self, rate: f64) {
        if self.rate != rate {
            self.incoming.fill(([0.; 2], 0.));
            self.cursor = 0;
            self.previous = [0.; 2];
            self.output = [0.; 2];
            self.rate = rate;
        }
    }

    #[inline(always)]
    fn convert<const MOVING: bool>(
        &mut self,
        precision: Precision,
        rate: f64,
        points: &[[f32; 1]],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut a = [0.; DELAY];
        let mut b = [0.; DELAY];
        a[..left.len()].copy_from_slice(left);
        b[..right.len()].copy_from_slice(right);
        if MOVING {
            self.path.render_curve(precision, rate, points, left, right);
        } else {
            self.path.render(precision, rate, &points[0], left, right);
        }
        let scale = math::scale(rate);
        let fixed = slew::threshold(points[0][0], scale);
        for (i, (x, y)) in left.iter_mut().zip(right).enumerate() {
            let bound = if MOVING {
                slew::threshold(points[i][0], scale)
            } else {
                fixed
            };
            let (dry, step) =
                std::mem::replace(&mut self.incoming[self.cursor], ([a[i], b[i]], bound));
            self.cursor = (self.cursor + 1) % DELAY;
            [*x, *y] = self.endpoint(dry, [*x, *y], step);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_limits_match_one_host_frame_at_a_time() {
        assert!(!Limiter::accepts_curve(192000.));
        let (mut grouped, mut scalar) = (Limiter::default(), Limiter::default());
        for rate in [44100., 44100.125, 48000., 95999.9, 96000., 191999.99] {
            for precision in [Precision::Double, Precision::Single] {
                for block in 0..8 {
                    let curve: [[f32; 1]; 32] =
                        std::array::from_fn(|i| [((i + block * 3) % 9) as f32 / 8.]);
                    let mut a: [f64; 32] =
                        std::array::from_fn(|i| ((i + block * 32) as f64 * 0.419).sin());
                    let mut b = a.map(|x| x * -0.875);
                    let (mut l, mut r) = (a, b);
                    grouped.render_curve(precision, rate, &curve, &mut a, &mut b);
                    for (i, p) in curve.iter().enumerate() {
                        scalar.render(precision, rate, p, &mut l[i..=i], &mut r[i..=i]);
                    }
                    assert_eq!(a.map(f64::to_bits), l.map(f64::to_bits));
                    assert_eq!(b.map(f64::to_bits), r.map(f64::to_bits));
                }
            }
        }
    }

    #[test]
    fn the_original_cascade_runs_at_the_selected_clock() {
        let params = [0.68];
        let mut effect = Limiter::default();
        let mut reference = State::default();
        let mut a: [f64; 1024] = std::array::from_fn(|i| 0.5 * (i as f64 * 0.723).sin());
        let mut b = a.map(|x| -x);
        let (mut l, mut r) = (a, b);
        effect.render(Precision::Double, 192000., &params, &mut a, &mut b);
        reference.render(Precision::Double, 192000., &params, &mut l, &mut r);
        assert_eq!(a, l);
        assert_eq!(b, r);
    }

    #[test]
    fn the_output_limit_includes_reconstruction_and_fractional_session_rates() {
        for rate in [
            44100., 44100.125, 48000., 88200., 96000., 132300., 176400., 191999.99, 192000.,
        ] {
            let mut effect = Limiter::default();
            let mut a: [f64; 2048] = std::array::from_fn(|i| if i % 13 < 6 { 1. } else { -1. });
            let mut b = a.map(|x| -x);
            effect.render(Precision::Double, rate, &[0.68], &mut a, &mut b);
            let bound = slew::threshold(0.68, math::scale(rate));
            for signal in [&a, &b] {
                let step = signal
                    .windows(2)
                    .map(|w| (w[1] - w[0]).abs())
                    .fold(0., f64::max);
                assert!(
                    step > bound * 0.99 && step <= bound + 1e-14,
                    "{rate}: {step}"
                );
            }
        }
    }
}
