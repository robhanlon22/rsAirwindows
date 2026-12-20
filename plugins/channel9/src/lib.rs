//! Channel9 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{self, channel},
    math, noise, stages,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bass: [channel::Bass; 2],
    slew: [channel::Slew; 2],
    silence: stages::StereoSilence,
    filter_idle: stages::DampedIdle,
    pre: console::Lowpass,
    post: console::Lowpass,
    drive: channel::DriveMatch,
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
        let &[desk, drive, output] = params;
        let trim = f64::from(output);
        let scale = math::scale(rate);
        let model = channel::Model::new(MODES.index(desk), scale);
        let drive = channel::Drive::new(drive);
        let cutoff = model.cutoff / rate;
        let filter = cutoff < 0.49999;
        // At lower rates some desks bypass both ultrasonic filters.
        let hold = stages::Hold::new(rate, 44_100.);
        let quiet = self.silence.count_block_at([left, right], hold);
        match self.filter_idle.advance_at(filter, left.len(), quiet, hold) {
            stages::Resume::Release(missed) => {
                self.drive.release(missed);
                self.pre.release(missed);
                self.post.release(missed);
            }
            stages::Resume::Reset => {
                self.drive = channel::DriveMatch::default();
                self.pre = console::Lowpass::default();
                self.post = console::Lowpass::default();
            }
            _ => {}
        }
        if filter {
            let [pre, post] = self.drive.tune(
                rate,
                44_100.,
                model.cutoff,
                [1.618033988749895, 0.6180339887498949],
            );
            self.pre.tune(cutoff, pre);
            self.post.tune(cutoff, post);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let input = if filter {
                self.drive.before(self.pre.filter_flushed(input))
            } else {
                input
            };
            let output = std::array::from_fn(|i| {
                let low = self.bass[i].process(&model, |bass| {
                    if bass.abs() < 1.18e-37 {
                        *bass = 0.;
                    }
                    drive.track_bass(input[i], bass, model.bass)
                });
                let dry = input[i] - low;
                let driven = drive.saturate(dry);
                let limited = self.slew[i].limit(driven, &model);
                limited * trim
            });
            let output = if filter {
                self.post.filter_flushed(self.drive.after(output))
            } else {
                output
            };
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
