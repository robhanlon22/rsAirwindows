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

fn shape(x: f64) -> f64 {
    let sample = x.sin();
    sample + (sample * 2.0).sin() / 2.0
}

fn harmonics(mut sample: f64, previous: f64, stages: f64, brightness: f64) -> f64 {
    // Each order sees the result of the last one. Once the gate reaches
    // zero the sample is unchanged. All higher orders scale the same
    // difference by a larger square, so their gates stay closed too.
    let whole = stages as i32;
    let part = stages - f64::from(whole);
    for order in 2..=whole {
        if order == whole && part == 0. {
            break;
        }
        let n = f64::from(order);
        let change = ((sample - previous) * brightness * (n * n)).abs();
        if change >= 1.0 {
            break;
        }
        let harmonic = (sample * n).sin() / (n * n * n) * (1.0 - change);
        // Only the newly admitted harmonic is fractional.
        sample += if order == whole {
            harmonic * part
        } else {
            harmonic
        };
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
                let input = self.noise.high_gain_input(*l, *r).map(|x| shape(x * gain));
                let shaped =
                    self.depth
                        .render_with(stages, rate, &mut self.previous, |count, previous| {
                            let frame = std::array::from_fn(|i| {
                                harmonics(
                                    input[i],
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

#[test]
fn gated_harmonics_match_the_full_series() {
    for input in [-7.4, -0., 0., 0.125, 0.8, 5.5] {
        for previous in [-1., -0., 0., 0.25, 1.] {
            for brightness in [0., 0.01, 0.15] {
                for depth in [2., 2.25, 6., 8.6, 13.99, 14.] {
                    let mut full = shape(input);
                    for order in 2..=14 {
                        let n = f64::from(order);
                        let part = (depth - n).clamp(0., 1.);
                        if part == 0. {
                            break;
                        }
                        let change = ((full - previous) * brightness * (n * n)).abs();
                        full += (full * n).sin() / n.powf(3.) * (1. - change).max(0.) * part;
                    }
                    let gated = harmonics(shape(input), previous, depth, brightness);
                    assert_eq!(gated.to_bits(), full.to_bits());
                }
            }
        }
    }
}
