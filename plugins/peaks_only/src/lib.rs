//! PeaksOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    // The longest age at 192 kHz is about 971 frames.
    history: History<[[f64; 2]; 4], 1024>,
    delays: [Delay; 4],
    rate: f64,
    noise: noise::Stereo,
}

// A third-order Thiran section supplies the fractional age while
// preserving unit magnitude inside the allpass. Keep 2.5–3.5 samples
// in this section, away from marginal poles. At integer ages d = 3,
// all three coefficients vanish and it becomes a pure delay.
#[derive(Default)]
struct Delay {
    whole: usize,
    coefficients: [f64; 3],
    memory: [[f64; 3]; 2],
}

impl Delay {
    fn new(age: f64) -> Self {
        let whole = age.round() as usize - 3;
        let d = age - whole as f64;
        let a = (d - 3.) / (d + 1.);
        let b = a * (d - 2.) / (d + 2.);
        let c = b * (d - 1.) / (d + 3.);
        Self {
            whole,
            coefficients: [-3. * a, 3. * b, -c],
            memory: Default::default(),
        }
    }

    fn frame(&mut self, input: [f64; 2]) -> [f64; 2] {
        let [a, b, c] = self.coefficients;
        std::array::from_fn(|i| {
            let x = input[i];
            let [u, v, w] = self.memory[i];
            let y = u + c * x;
            self.memory[i] = [v + b * x - a * y, w + a * x - b * y, x - c * y];
            y
        })
    }
}

fn expand(sample: f64) -> f64 {
    sample.clamp(-1.0, 1.0).asin()
}

impl State {
    fn allpasses(&mut self, mut frame: [f64; 2]) -> [f64; 2] {
        let mut sends = [[0.; 2]; 4];
        for (stage, delay) in self.delays.iter_mut().enumerate() {
            // The newest frame is still the previous one. Commit all
            // four sends together after the last stage has read it.
            let delayed = delay.frame(self.history.at(delay.whole - 1)[stage]);
            let current = std::array::from_fn(|i| expand(frame[i]) - delayed[i] * 0.5);
            sends[stage] = current;
            frame = std::array::from_fn(|i| current[i] * 0.5 + delayed[i]);
        }
        self.history.push(sends);
        frame
    }
}

impl Kernel<0> for State {
    fn reset(&mut self) {
        self.history.reset();
        self.rate = 0.;
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if self.rate != rate {
            self.history.reset();
            self.rate = rate;
            self.delays = [149., 179., 191., 223.].map(|x| Delay::new(x * math::scale(rate)));
        }
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.allpasses(self.noise.input(*l, *r));
            [*l, *r] = self
                .noise
                .output(frame.map(|x| expand(x) * 0.63679), precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([]);
}

#[test]
fn fractional_sections_preserve_amplitude_and_low_frequency_delay() {
    for rate in [44100., 47933.625, 48000., 88200., 96000., 192000.] {
        for ticks in [149., 179., 191., 223.] {
            let age = ticks * math::scale(rate);
            let mut delay = Delay::new(age);
            let (mut energy, mut sum, mut moment) = (0., 0., 0.);
            for i in 0..128 {
                let [sample, right] = delay.frame([if i == 0 { 1. } else { 0. }, 0.]);
                assert_eq!(right, 0.);
                energy += sample * sample;
                sum += sample;
                moment += sample * f64::from(i);
            }
            assert!((energy - 1.).abs() < 1e-11);
            assert!((sum - 1.).abs() < 1e-11);
            assert!((moment + delay.whole as f64 - age).abs() < 1e-10);
        }
    }
}
