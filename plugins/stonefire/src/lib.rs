//! Stonefire · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, air, filters::kalman, math, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    channels: [Channel; 2],
    gains: ramp::Targets<3>,
    noise: noise::Stereo,
}

#[derive(Debug, Default)]
struct Channel {
    air: air::Predictor,
    bass: kalman::Predictor,
}

impl Channel {
    fn process(
        &mut self,
        input: f64,
        tuning: &air::Tuning,
        range: f64,
        [air, fire, stone]: [f64; 3],
    ) -> f64 {
        let ground = self.air.ground(input, tuning);
        let low = self.bass.process(ground, range) * 0.777;
        air::mix(input, ground, air, low * stone + (ground - low) * fire)
    }
}

fn gain(level: f64, band: usize, air_exponent: f64) -> f64 {
    if level < 1.0 {
        1.0 - (1.0 - level).powf(2.0)
    } else if band == 0 {
        level.powf(air_exponent)
    } else {
        level * level
    }
}

impl Kernel<4> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let &[air, fire, stone, range] = params;
        let scale = math::scale(sample_rate);
        let tuning = air::Tuning::new(scale);
        let exponent = 3.0 + scale.sqrt();
        let levels = self
            .gains
            .update_in(span, [air, fire, stone].map(|x| f64::from(x) * 2.0));
        let range = 1.0 - f64::from(range).powf(2.0);
        for (l, r, ramp) in span.frames(left, right) {
            let dry = self.noise.input(*l, *r);
            let linear = levels.at(ramp);
            let gains = std::array::from_fn(|i| gain(linear[i], i, exponent));
            let frame =
                std::array::from_fn(|i| self.channels[i].process(dry[i], &tuning, range, gains));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
