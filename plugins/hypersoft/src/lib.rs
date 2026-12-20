//! Hypersoft · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, noise, ramp};

type Smoothed = ramp::Continuous<ramp::Batched<State>, 4, 0b1101, ramp::Reversible<0b1001>>;
airwindows_dsp::plugin!(stereo, Smoothed, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    depth: ramp::Crossfade<f64>,
    previous: [[[f64; 2]; 6]; 2],
}

fn taper(value: f64) -> f64 {
    let gain = value * 2.0;
    if gain > 1.0 {
        gain * gain
    } else {
        1.0 - (1.0 - gain).powf(2.0)
    }
}

fn harmonics(x: f64, previous: f64, stages: f64, brightness: f64) -> f64 {
    let mut sample = x.sin();
    sample += (sample * 2.0).sin() / 2.0;
    let harmonic = |x: f64, n: f64| {
        let change = ((x - previous) * brightness * (n * n)).abs();
        (x * n).sin() / n.powf(3.0) * (1.0 - change).max(0.0)
    };
    let whole = stages as i32;
    for order in 2..whole {
        sample += harmonic(sample, f64::from(order));
    }
    // Only the newly admitted harmonic is fractional. Store the
    // resulting signal so the next frame sees the same blend.
    let part = stages - f64::from(whole);
    if part > 0. {
        sample += harmonic(sample, f64::from(whole)) * part;
    }
    sample
}

impl ramp::Segments<4> for State {
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 4>>,
    ) {
        // Each order owns its delayed feedback while a transition is in progress.
        // The latest completed output is already one host sample old.
        let tap = airwindows_dsp::delay::FractionalTap::new(airwindows_dsp::math::scale(rate) - 1.);
        for (params, left, right) in segments {
            let [drive, depth, bright, pad] = params.map(f64::from);
            let gain = taper(drive);
            let trim = taper(pad) * 0.68;
            let stages = airwindows_dsp::stages::floor_depth(depth * 12.0 + 2.);
            let brightness = (1.0 - bright) * 0.15;
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.high_gain_input(*l, *r);
                let shaped =
                    self.depth
                        .render_with(stages, rate, &mut self.previous, |count, previous| {
                            let frame = std::array::from_fn(|i| {
                                harmonics(
                                    input[i] * gain,
                                    tap.read(|age| previous[age][i]),
                                    count,
                                    brightness,
                                )
                            });
                            previous.copy_within(..5, 1);
                            previous[0] = frame;
                            frame
                        });
                let output = shaped.map(|x| x * trim);
                [*l, *r] = self.noise.output(output, precision);
            }
        }
    }
}
