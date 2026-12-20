//! Distortion · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, distortion::Shaper, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Retraced<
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

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    mode: ramp::Crossfade<Shaper>,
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
        // The original output cascade starts at stage one.
        let tail = (count / 2).saturating_sub(1);
        if !left.is_empty() {
            for channel in &mut self.channels {
                channel.before[count..].fill(0.);
                channel.after[tail..].fill(0.);
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let smoothed: [f64; 2] = std::array::from_fn(|ch| {
                average(dry[ch] * input, &mut self.channels[ch].before[..count])
            });
            let transfer = self
                .mode
                .render(shaper, rate, |s| smoothed.map(|x| s.apply(x)));
            let shaped = std::array::from_fn(|ch| {
                average(transfer[ch], &mut self.channels[ch].after[..tail]) * output
            });
            [*l, *r] = self.noise.output(shaped, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0.5, 0.5, 0.5, 1.]);
}
