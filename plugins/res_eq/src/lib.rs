//! ResEQ · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, delay, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ResEQ",
    "rsreso",
    &[
        Parameter::new("Reso 1", 0.0),
        Parameter::new("Reso 2", 0.0),
        Parameter::new("Reso 3", 0.0),
        Parameter::new("Reso 4", 0.0),
        Parameter::new("Reso 5", 0.0),
        Parameter::new("Reso 6", 0.0),
        Parameter::new("Reso 7", 0.0),
        Parameter::new("Reso 8", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

const TAPS: usize = 59;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Band {
    frequency: f64,
    gain: f64,
}

impl Band {
    fn response(self, age: f64, window: f64) -> f64 {
        let angle = age * self.frequency;
        let wave = if angle < 1.57079633 {
            (angle * 2.0).sin()
        } else {
            angle.cos()
        };
        wave * window * self.gain
    }
}

#[derive(Debug)]
struct Resonances {
    bands: [Band; 8],
    taps: [f64; TAPS],
    next: usize,
    pending: usize,
}

impl Default for Resonances {
    fn default() -> Self {
        Self {
            bands: [Band::default(); 8],
            taps: [0.0; TAPS],
            next: 0,
            pending: 0,
        }
    }
}

impl Resonances {
    fn retune(&mut self, controls: [f32; 8], scale: f64) {
        let bands = controls.map(|control| {
            let value = f64::from(control);
            Band {
                frequency: value * value,
                gain: (value + 0.2) / scale,
            }
        });
        if self.bands != bands {
            self.bands = bands;
            self.pending = TAPS;
        }
    }

    // Two taps per audio frame. Tap n is ready before the first input
    // can reach it. The cursor keeps moving when automation is continuous.
    #[inline]
    fn advance(&mut self) -> &[f64; TAPS] {
        // Advance even when all taps are current, so the next change
        // begins at the same point as a continuously rotating sweep.
        let start = self.next;
        self.next = (start + 2) % TAPS;
        if self.pending != 0 {
            for index in [start, (start + 1) % TAPS] {
                let age = (index + 1) as f64;
                let window = (age / 19.098992).sin();
                let mut tap = 0.0;
                for band in self.bands {
                    tap += band.response(age, window);
                }
                self.taps[index] = tap;
            }
            self.pending = self.pending.saturating_sub(2);
        }
        &self.taps
    }
}

type History = delay::History<[f64; 2], TAPS>;

fn convolve(history: &mut History, input: [f64; 2], taps: &[f64; TAPS]) -> [f64; 2] {
    // Start at the previous sample. Accumulate both slices in age
    // order before replacing the oldest frame with the current input.
    let (recent, older) = history.as_slices();
    let (early, late) = taps.split_at(recent.len());
    let [mut left, mut right] = recent[0].map(|x| x * early[0]);
    for (frames, weights) in [(&recent[1..], &early[1..]), (older, late)] {
        for ([l, r], &weight) in frames.iter().zip(weights) {
            left += l * weight;
            right += r * weight;
        }
    }
    history.push(input);
    [left / 12.0, right / 12.0]
}

#[derive(Debug, Default)]
struct State {
    response: Resonances,
    history: History,
    noise: noise::Stereo,
}

impl Kernel<9> for State {
    fn reset(&mut self) {
        self.response = Resonances::default();
        self.history.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [controls @ .., wet] = *params;
        self.response.retune(controls, math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let filtered = convolve(&mut self.history, dry, self.response.advance());
            let mixed = math::mix(dry, filtered, f64::from(wet));
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{History, Resonances, TAPS, convolve};

    #[test]
    fn retune_wraps_from_the_last_tap_to_the_first_in_one_frame() {
        let mut bank = Resonances::default();
        for _ in 0..29 {
            bank.advance();
        }
        bank.retune([0.1; 8], 1.0);
        bank.advance();
        assert_ne!(bank.taps[0], 0.0);
        assert_ne!(bank.taps[TAPS - 1], 0.0);
        assert!(bank.taps[1..TAPS - 1].iter().all(|&v| v == 0.0));
    }

    #[test]
    fn wet_taps_span_one_to_fifty_nine_samples() {
        let mut history = History::default();
        let mut taps = [0.; TAPS];
        taps[0] = 12.0;
        taps[TAPS - 1] = -6.0;
        assert_eq!(convolve(&mut history, [1., -1.], &taps), [0., 0.]);
        assert_eq!(convolve(&mut history, [0., 0.], &taps), [1., -1.]);
        for _ in 2..TAPS {
            assert_eq!(convolve(&mut history, [0., 0.], &taps), [0., 0.]);
        }
        assert_eq!(convolve(&mut history, [0., 0.], &taps), [-0.5, 0.5]);
    }

    #[test]
    fn every_tap_is_ready_for_the_first_impulse() {
        let mut bank = Resonances::default();
        let mut history = History::default();
        let mut controls = [0.; 8];
        controls[0] = 0.5;
        bank.retune(controls, 1.);
        assert_eq!(convolve(&mut history, [1., -1.], bank.advance()), [0., 0.]);
        for n in 1..=TAPS {
            let age = n as f64;
            let wave = if n <= 6 {
                (age / 2.).sin()
            } else {
                (age / 4.).cos()
            };
            let expected = wave * (age / 19.098992).sin() * 0.7 / 12.;
            let actual = convolve(&mut history, [0., 0.], bank.advance());
            assert_eq!(actual, [expected, -expected], "tap {n}");
        }
        assert_eq!(convolve(&mut history, [0.; 2], bank.advance()), [0.; 2]);
    }

    #[test]
    fn the_last_change_wins_even_when_controls_move_on_every_frame() {
        let mut bank = Resonances::default();
        for frame in 0..100 {
            bank.retune([frame as f32 / 100.; 8], 1.);
            bank.advance();
        }
        bank.retune([0.75; 8], 1.);
        for _ in 0..TAPS.div_ceil(2) {
            bank.advance();
        }
        let response = bank.taps;
        assert!(response.iter().all(|tap| *tap != 0.));
        bank.retune([0.75; 8], 2.);
        for _ in 0..TAPS.div_ceil(2) {
            bank.advance();
        }
        assert_eq!(bank.taps, response.map(|x| x / 2.));
    }
}
