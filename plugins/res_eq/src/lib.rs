//! ResEQ · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

// Only the resonant taps use past samples. The dry path mixes in the current frame.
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

#[derive(Debug)]
struct Resonances {
    taps: [f64; TAPS],
    next: usize,
}

impl Default for Resonances {
    fn default() -> Self {
        Self {
            taps: [0.0; TAPS],
            next: 0,
        }
    }
}

impl Resonances {
    // Both channels share a response. Each host block retunes exactly two
    // successive taps, even when the mix is dry or the block is one frame.
    fn retune(&mut self, controls: [f32; 8], scale: f64) {
        let resonances = controls.map(|control| {
            let value = f64::from(control);
            (value.powf(2.0), (value + 0.2) / scale)
        });
        for _ in 0..2 {
            let age = (self.next + 1) as f64;
            let window = (age / 19.098992).sin();
            let mut tap = 0.0;
            for (frequency, gain) in resonances {
                let angle = age * frequency;
                let wave = if angle < 1.57079633 {
                    (angle * 2.0).sin()
                } else {
                    angle.cos()
                };
                tap += wave * window * gain;
            }
            self.taps[self.next] = tap;
            self.next = (self.next + 1) % TAPS;
        }
    }
}

#[derive(Debug)]
struct History([[f64; 2]; TAPS]);

impl Default for History {
    fn default() -> Self {
        Self([[0.0; 2]; TAPS])
    }
}

impl History {
    fn convolve(&mut self, input: [f64; 2], taps: &[f64; TAPS]) -> [f64; 2] {
        // Start with the previous frame. Keep the original accumulation order.
        let [mut left, mut right] = self.0[0].map(|x| x * taps[0]);
        for ([l, r], &tap) in self.0[1..].iter().zip(&taps[1..]) {
            left += l * tap;
            right += r * tap;
        }
        self.0.copy_within(..TAPS - 1, 1);
        self.0[0] = input;
        [left / 12.0, right / 12.0]
    }
}

#[derive(Debug, Default)]
struct State {
    response: Resonances,
    history: History,
    noise: noise::Stereo,
}

impl Kernel<9> for State {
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
            let filtered = self.history.convolve(dry, &self.response.taps);
            let mixed = math::mix(dry, filtered, f64::from(wet));
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{History, Resonances, TAPS};

    #[test]
    fn retune_wraps_from_the_last_tap_to_the_first_in_one_block() {
        let mut bank = Resonances::default();
        for _ in 0..29 {
            bank.retune([0.0; 8], 1.0);
        }
        bank.retune([0.1; 8], 1.0);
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
        assert_eq!(history.convolve([1., -1.], &taps), [0., 0.]);
        assert_eq!(history.convolve([0., 0.], &taps), [1., -1.]);
        for _ in 2..TAPS {
            assert_eq!(history.convolve([0., 0.], &taps), [0., 0.]);
        }
        assert_eq!(history.convolve([0., 0.], &taps), [-0.5, 0.5]);
    }
}
