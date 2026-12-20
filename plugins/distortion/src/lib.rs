//! Distortion · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, distortion::Shaper, noise};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Return<State, 4, 3, false, 96000>,
        4,
        0b1101,
    >,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct Channel {
    before: [f64; 8],
    after: [f64; 3],
}

fn average(mut sample: f64, stages: &mut [f64]) -> f64 {
    for stage in stages {
        sample = (sample + std::mem::replace(stage, sample)) * 0.5;
    }
    sample
}

impl Channel {
    fn process(&mut self, input: f64, count: usize, shaper: Shaper) -> f64 {
        let smoothed = average(input, &mut self.before[..count]);
        let shaped = shaper.apply(smoothed);
        // The original output cascade starts at stage one, skipping zero.
        let tail = (count / 2).saturating_sub(1);
        average(shaped, &mut self.after[..tail])
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[input, mode, output, _] = params;
        let gain = |control: f32| 10.0_f64.powf((f64::from(control) - 0.5) * 24.0 / 20.0);
        let input = gain(input);
        let output = gain(output);
        let shaper = Shaper::new(mode, 1.5);
        let count = ((rate / 25000.0) as usize).min(8);
        if !left.is_empty() {
            let tail = (count / 2).saturating_sub(1);
            for channel in &mut self.channels {
                channel.before[count..].fill(0.);
                channel.after[tail..].fill(0.);
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let shaped = std::array::from_fn(|ch| {
                self.channels[ch].process(dry[ch] * input, count, shaper) * output
            });
            [*l, *r] = self.noise.output(shaped, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0.5, 0.5, 0.5, 1.]);
}
