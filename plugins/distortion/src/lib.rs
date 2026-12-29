//! Distortion · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, distortion::Shaper, math, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    ramp::Retraced<State, 4, 0b1101>,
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
        let &[input, mode, output, wet] = params;
        let gain = |control: f32| 10.0_f64.powf((f64::from(control) - 0.5) * 24.0 / 20.0);
        let input = gain(input);
        let output = gain(output);
        let shaper = Shaper::new(mode, 1.5);
        // Every stage averages consecutive host samples. The original
        // adds one input stage at each multiple of 25 kHz.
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
            let dry = [*l, *r];
            let guarded = self.noise.high_gain_input(*l, *r);
            let smoothed: [f64; 2] = std::array::from_fn(|ch| {
                average(guarded[ch] * input, &mut self.channels[ch].before[..count])
            });
            let transfer = self
                .mode
                .render(shaper, rate, |s| smoothed.map(|x| s.apply(x)));
            let shaped = std::array::from_fn(|ch| {
                average(transfer[ch], &mut self.channels[ch].after[..tail]) * output
            });
            [*l, *r] = self
                .noise
                .output(math::mix(dry, shaped, f64::from(wet)), precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([0.5, 0.5, 0.5, 1.]);
}

#[test]
fn a_one_frame_mode_edit_reaches_the_shared_output_averages() {
    // At 192 kHz a step toward Drive spans 1/384 of the fade. Going
    // straight back leaves one changed sample in two cascaded averages.
    let rate = 192000.;
    let mut fx = (DESCRIPTOR.activate)(rate);
    let mut l = [0.5; 36];
    let mut r = [-0.5; 36];
    for (start, end, mode) in [(0, 32, 0.), (32, 33, 0.25), (33, 36, 0.)] {
        fx.process(
            rate,
            &[0.5, mode, 0.5, 0.75],
            &mut l[start..end],
            &mut r[start..end],
        );
    }
    let density = 0.5_f64.sin();
    let drive = 1.5 * 0.5 * (1. - 0.3 * 0.3);
    for (i, weight) in [0.25, 0.5, 0.25, 0.].into_iter().enumerate() {
        let wet = density + (drive - density) / 384. * weight;
        let expected = 0.75 * wet + 0.25 * 0.5;
        assert!((l[32 + i] - expected).abs() < 1e-12);
        assert!((r[32 + i] + expected).abs() < 1e-12);
    }
}
