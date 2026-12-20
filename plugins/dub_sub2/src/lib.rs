//! DubSub2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, tape::HeadFilters};

// Keep the cubic head-bump integrator and its two narrow filters on the same clock.
type Clocked = airwindows_dsp::resample::Wet<State, 3, 2>;
airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<Clocked,3>,metadata::METADATA);

#[derive(Default)]
struct State {
    bump: [f64; 2],
    filters: HeadFilters,
    noise: noise::Stereo,
}

impl State {
    fn head_bump(&mut self, input: [f64; 2], drive: f64, decay: f64) -> [f64; 2] {
        for (bump, sample) in self.bump.iter_mut().zip(input) {
            *bump += sample * drive;
            math::cubic_feedback(bump, decay);
        }
        [
            self.filters.left(self.bump[0]),
            self.filters.right(self.bump[1]),
        ]
    }
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[amount, frequency, wet] = params;
        let scale = math::scale(rate);
        let drive = f64::from(amount) * 0.1 / scale;
        let decay = 0.0618 / scale.sqrt();
        let center = (f64::from(frequency * frequency) * 175.0 + 25.0) / rate;
        self.filters.tune(center);
        let wet = f64::from(wet);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let bump = self.head_bump(input, drive, decay);
            let frame = std::array::from_fn(|i| bump[i] * wet + input[i] * (1.0 - wet));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
