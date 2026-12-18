//! PeaksOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    // The longest delay at 192 kHz is 970 frames. Keep a continuous
    // timeline so a longer delay reads the current stream at its new age.
    history: History<[[f64; 2]; 4], 1024>,
    noise: noise::Stereo,
}

fn expand(sample: f64) -> f64 {
    sample.clamp(-1.0, 1.0).asin()
}

impl State {
    fn allpasses(&mut self, mut frame: [f64; 2], delays: [usize; 4]) -> [f64; 2] {
        let mut sends = [[0.; 2]; 4];
        for (stage, delay) in delays.into_iter().enumerate() {
            // The newest frame is still the previous one. Commit all
            // four sends together after the last stage has read it.
            let delayed = self.history.at(delay - 1)[stage];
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
        let scale = math::scale(rate);
        let delays = [149.0, 179.0, 191.0, 223.0].map(|x| (x * scale) as usize);
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.allpasses(self.noise.input(*l, *r), delays);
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
