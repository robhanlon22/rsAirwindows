//! PunchyDeluxe · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::purest, guitar, math, noise};

airwindows_dsp::plugin!(stereo, guitar::Voiced<State>, metadata::METADATA);

#[derive(Default)]
struct State {
    bands: airwindows_dsp::ramp::Levels<13>,
    levels: airwindows_dsp::ramp::Levels<2>,
    selection: airwindows_dsp::stages::Selection<16>,
    noise: noise::Stereo,
    eq: guitar::Stack<12, 16>,
    stages: [[purest::Compensation; 16]; 2],
    finish: [purest::Compensation; 2],
}

impl Kernel<10> for State {
    fn reset(&mut self) {
        self.bands = Default::default();
        self.levels = Default::default();
        self.selection = Default::default();
        self.eq.clear();
        self.noise = Default::default();
        self.stages = Default::default();
        self.finish = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let frequency = 0.92 / scale + scale * 0.01;
        let tuning = 0.618 + scale * 0.0055;
        let guitar::Deluxe { gains, drive, pad } = guitar::Deluxe::from_bands(params);
        // Retire idle stages on the original requested-depth schedule.
        let poles = airwindows_dsp::stages::floor_depth(drive * 11.0).ceil() as usize;
        self.eq.prepare(poles, left, right, |stage| {
            for channel in &mut self.stages {
                channel[stage] = Default::default();
            }
        });
        // Each band and the strongest band's drive can compound
        // through fifteen stages. Give these gains a four-ms turn.
        let motion_rate = 2. * rate;
        for (left, right) in left.chunks_mut(2).zip(right.chunks_mut(2)) {
            let depth = airwindows_dsp::stages::floor_depth(drive * 11.0);
            let mut stable = left.len() > 1 && self.selection.holds(depth);
            let mut automation = [([0.; 13], [0.; 2]); 2];
            for entry in &mut automation[..left.len()] {
                *entry = (
                    self.bands.follow(gains, motion_rate),
                    self.levels.follow([drive, pad], motion_rate),
                );
                stable &= *entry == (gains, [drive, pad]);
            }
            if stable {
                self.eq.cascade::<false, true, _>(
                    &self.noise,
                    left,
                    right,
                    poles,
                    (&gains, frequency, tuning),
                    |stage, mut frame| {
                        for (ch, x) in frame.iter_mut().enumerate() {
                            let driven = *x * drive;
                            *x = self.stages[ch][stage].apply(driven, purest::channel(driven));
                        }
                        frame
                    },
                );
            }
            for ((l, r), (gains, [drive, level])) in left.iter_mut().zip(right).zip(automation) {
                let pad = level;
                let frame = if stable {
                    [*l, *r]
                } else {
                    let depth = airwindows_dsp::stages::floor_depth(drive * 11.0);
                    let frame = self.noise.high_gain_input(*l, *r);
                    self.selection
                        .process_fractional(depth, rate, frame, |stage, frame, _| {
                            let mut frame =
                                self.eq.equalize(stage, frame, &gains, frequency, tuning);
                            for (ch, x) in frame.iter_mut().enumerate() {
                                let driven = *x * drive;
                                *x = self.stages[ch][stage].apply(driven, purest::channel(driven));
                            }
                            frame
                        })
                };
                let output = std::array::from_fn(|ch| {
                    let x = frame[ch] * pad;
                    self.finish[ch].apply(x, purest::channel(x))
                });
                [*l, *r] = self.noise.output_decorrelated(output, precision);
            }
        }
    }
}
